use std::sync::Arc;

use crate::fixture;

mod guest;
use engine::{
    error_info, Cancel, Engine, InstallRequest, JavaTarget, Job, ProcessSupervisor, ServerRuntime,
    Side,
};
use proto::content::{ContentKind, SearchQuery, VersionQuery};
use proto::error::ErrorInfo;
use proto::minecraft::Edition;

async fn install_request_error(engine: &Engine, version: &str, built: &[&str]) -> String {
    let dir = tempfile::tempdir().expect("entry dir");
    let processes = ProcessSupervisor::new(dir.path().join("processes"));
    let built: Vec<String> = built.iter().map(|path| path.to_string()).collect();
    let request = InstallRequest {
        game_version: version,
        loader_version: None,
        root: dir.path(),
        meta: dir.path(),
        built: &built,
        java: None,
        cache: None,
        processes: &processes,
        schema: None,
    };
    let cancel = Cancel::new();
    let report = |_: &_| {};
    let error = engine
        .minecraft()
        .install(
            Side::Server,
            Edition::Java,
            "flavor.loom",
            &request,
            &Job::new(&report, &cancel),
        )
        .await
        .expect_err("the plan is refused");
    format!("{error:#}")
}

#[tokio::test]
async fn a_plugin_flavor_lists_resolves_and_names_nothing_outside_its_entry_or_hosts() {
    let home = tempfile::tempdir().expect("temp home");
    let engine = Arc::new(fixture::engine(home.path(), vec![], vec![]));
    let plugins = guest::plugins(home.path());
    plugins.provide(engine.clone());
    guest::install(&plugins, home.path(), "flavor", "flavor").await;
    guest::install(&plugins, home.path(), "acme", "java").await;

    let minecraft = engine.minecraft();
    let listed = |side, edition| {
        minecraft
            .flavors(side, edition)
            .into_iter()
            .map(|flavor| flavor.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(listed(Side::Server, Edition::Java), ["flavor.loom"]);
    assert_eq!(listed(Side::Client, Edition::Java), ["flavor.loom"]);
    let slate_listed = listed(Side::Server, Edition::Bedrock);
    assert_eq!(
        slate_listed.contains(&"flavor.slate".to_owned()),
        cfg!(any(unix, windows))
    );

    let profile = minecraft
        .resolve_server(Edition::Java, "loom", "1.21", None, home.path(), None)
        .await
        .expect("resolves");
    assert_eq!(profile.flavor, "flavor.loom");
    assert!(matches!(profile.runtime, ServerRuntime::Java { .. }));

    for (flavor, version) in [("slate", "escape"), ("slate", "absolute"), ("loom", "args")] {
        let edition = if flavor == "slate" {
            Edition::Bedrock
        } else {
            Edition::Java
        };
        let error = minecraft
            .resolve_server(edition, flavor, version, None, home.path(), None)
            .await
            .expect_err("a path outside the entry is refused");
        assert!(
            format!("{error:#}").contains("unsafe artifact path"),
            "{flavor} {version}: {error:#}"
        );
    }
    assert!(
        install_request_error(&engine, "extra", &["loom-server.jar"])
            .await
            .contains("does not name as built")
    );
    assert!(install_request_error(&engine, "1.21", &["../evil.jar"])
        .await
        .contains("unsafe artifact path"));
    let stranger = install_request_error(&engine, "stranger", &["loom-server.jar"]).await;
    assert!(stranger.contains("evil.example.test"), "{stranger}");

    let java = engine.java().provider("acme.acme").expect("registered");
    let target = JavaTarget {
        os: "linux".into(),
        arch: "x64".into(),
    };
    let error = java.resolve(8, &target).await.err().expect("no Java 8");
    assert!(
        !matches!(error_info(error), ErrorInfo::Internal { .. }),
        "a provider failure keeps its type"
    );
    assert_eq!(java.releases().await.expect("releases")[0].major, 21);

    plugins.disable("flavor", false).await.expect("disable");
    assert!(listed(Side::Server, Edition::Java).is_empty());
}

#[tokio::test]
async fn a_plugin_source_is_stamped_as_its_own_and_cannot_name_a_file_outside_the_entry() {
    let home = tempfile::tempdir().expect("temp home");
    let engine = Arc::new(fixture::engine(home.path(), vec![], vec![]));
    let plugins = guest::plugins_with(home.path(), engine::builtins());
    plugins.provide(engine.clone());
    guest::install(&plugins, home.path(), "src", "source").await;

    let content = engine.content();
    let ids: Vec<_> = content.sources().into_iter().map(|s| s.id).collect();
    assert_eq!(ids, ["src.acme"]);

    let found = content
        .search(&SearchQuery {
            source: "src.acme".into(),
            kind: ContentKind::Mod,
            query: "sodium".into(),
            limit: 5,
            ..SearchQuery::default()
        })
        .await
        .expect("search");
    assert_eq!(found.hits[0].source, "src.acme");

    let versions = |project: &str| VersionQuery {
        source: "src.acme".into(),
        project: project.into(),
        ..VersionQuery::default()
    };
    let honest = content.versions(&versions("acme")).await.expect("versions");
    assert_eq!(honest[0].source, "src.acme");
    let error = content
        .versions(&versions("escape"))
        .await
        .expect_err("a file outside the entry is refused");
    assert!(
        format!("{error:#}").contains("unsafe filename"),
        "{error:#}"
    );

    let shown = content
        .project("src.acme", "icon", Some(ContentKind::Mod))
        .await
        .expect("project");
    assert_eq!(shown.icon_url, "https://img.example.test/icon.png");
    let gallery: Vec<_> = shown
        .gallery
        .iter()
        .map(|image| image.url.as_str())
        .collect();
    assert_eq!(
        gallery,
        ["https://img.example.test/shot.png"],
        "an image outside the plugin's unhashed hosts never reaches the image proxy"
    );

    let image = |url: &'static str, source: &'static str| {
        let engine = engine.clone();
        async move {
            let error = engine.fetch_image(url, source).await.expect_err(url);
            format!("{error:#}")
        }
    };
    let off_grant = image("https://evil.example.test/a.png", "src.acme").await;
    assert!(off_grant.contains("image refused"), "{off_grant}");
    let open = image("http://example.test/a.png", "").await;
    assert!(
        open.contains("image refused"),
        "an empty source is the open policy: {open}"
    );
    let unknown = image("https://img.example.test/a.png", "nosuch.src").await;
    assert!(
        !unknown.contains("image refused"),
        "an unknown source is refused by name: {unknown}"
    );

    plugins.disable("src", false).await.expect("disable");
    assert!(content.sources().is_empty());
    let withdrawn = image("https://img.example.test/a.png", "src.acme").await;
    assert!(
        !withdrawn.contains("image refused"),
        "a withdrawn source gets no image, not the open policy: {withdrawn}"
    );
}

fn pack_archive(dir: &std::path::Path, manifest: &str, extras: &[(String, usize)]) -> String {
    use std::io::Write;

    let path = dir.join("pack.zip");
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).expect("create the archive"));
    zip.start_file("pack.json", options).expect("manifest");
    zip.write_all(manifest.as_bytes()).expect("manifest");
    let kept = [("extras/keep.txt".to_owned(), 1)];
    let members = if extras.is_empty() { &kept[..] } else { extras };
    for (name, size) in members {
        zip.start_file(name, options).expect("member");
        zip.write_all(&vec![b'a'; *size]).expect("member");
    }
    zip.finish().expect("finish the archive");
    path.to_string_lossy().into_owned()
}

fn extras(count: usize, size: usize) -> Vec<(String, usize)> {
    (0..count)
        .map(|n| (format!("extras/{n}.txt"), size))
        .collect()
}

#[tokio::test]
async fn a_plugin_pack_format_imports_what_it_may_and_is_refused_the_rest() {
    const MIB: usize = 1024 * 1024;
    let (home, drops) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let engine = Arc::new(fixture::engine(
        home.path(),
        vec![fixture::Flavor::resolving("vanilla")],
        vec![],
    ));
    let plugins = guest::plugins_with(home.path(), engine::builtins());
    plugins.provide(engine.clone());
    guest::install(&plugins, home.path(), "replay", "pack").await;
    let (cancel, report) = (Cancel::new(), |_: &_| {});
    let import = || async {
        let path = drops.path().join("pack.zip");
        engine
            .import_instance(&path.to_string_lossy(), "", &Job::new(&report, &cancel))
            .await
    };
    let accepted = [
        ("a plain pack", "name=Cozy\nfile=mods/a.jar", vec![]),
        ("the member count cap", "name=Cozy", extras(1023, 1)),
        ("the member size cap", "name=Cozy", extras(1, 4 * MIB)),
        ("the total size cap", "name=Cozy", extras(7, 4 * MIB)),
    ];
    let refused = [
        (
            "a file leaving the game directory",
            "name=a\nfile=../escape.jar",
            vec![],
        ),
        ("a reserved file name", "name=a\nfile=mods/NUL.jar", vec![]),
        ("a tree leaving the pack", "name=a\ntree=../outside", vec![]),
        (
            "a download from an ungranted host",
            "name=a\nfetch=https://evil.example.test/x",
            vec![],
        ),
        (
            "an unhashed download from a host not granted as unhashed",
            "name=a\nfetch=https://cdn.example.test/x",
            vec![],
        ),
        (
            "a manifest that is not JSON",
            "name=a\ndelegate\nmanifest=not json",
            vec![],
        ),
        (
            "one member over the count cap",
            "name=Cozy",
            extras(1024, 1),
        ),
        (
            "one member over the size cap",
            "name=Cozy",
            extras(1, 4 * MIB + 1),
        ),
        (
            "members over the total cap",
            "name=Cozy",
            extras(8, 4 * MIB),
        ),
    ];

    for (what, manifest, members) in accepted {
        pack_archive(drops.path(), manifest, &members);
        let outcome = import().await.unwrap_or_else(|e| panic!("{what}: {e:#}"));
        engine.remove_instance(&outcome.record.id).expect("remove");
    }
    for (what, manifest, members) in refused {
        pack_archive(drops.path(), manifest, &members);
        assert!(import().await.is_err(), "{what}");
        assert!(
            engine.instances().list().is_empty(),
            "{what} left an instance"
        );
    }

    pack_archive(
        drops.path(),
        "name=Tuned\nmemory=999G\njvm=-javaagent:x.jar -Xss1M\nicon=../icon.png",
        &[],
    );
    let tuned = import()
        .await
        .expect("unsafe settings are dropped, not fatal");
    let id = &tuned.record.id;
    let config = |key| engine.instances().config_get(id, key).unwrap();
    assert_eq!(config("memory").unwrap_or_default(), "");
    assert_eq!(config("jvm-args").as_deref(), Some("-Xss1M"));
    let dropped = |setting: &str| {
        tuned.warnings.iter().any(|warning| {
            matches!(warning, proto::warning::WarningInfo::PackSettingDropped { setting: s, .. } if s == setting)
        })
    };
    assert!(
        dropped("memory") && dropped("jvm-args"),
        "{:?}",
        tuned.warnings
    );
    assert!(tuned
        .warnings
        .iter()
        .any(|warning| matches!(warning, proto::warning::WarningInfo::PackIconDropped { .. })));
    engine.remove_instance(id).expect("remove");

    pack_archive(drops.path(), "name=Cozy", &[]);
    plugins.disable("replay", false).await.expect("disable");
    assert!(import().await.is_err(), "a withdrawn format reads nothing");
}
