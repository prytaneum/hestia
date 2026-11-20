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
        .versions(&versions("evil"))
        .await
        .expect_err("a file outside the entry is refused");
    assert!(
        format!("{error:#}").contains("plain file name"),
        "{error:#}"
    );

    plugins.disable("src", false).await.expect("disable");
    assert!(content.sources().is_empty());
}
