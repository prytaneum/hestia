use std::path::Path;
use std::sync::{Arc, Mutex};

use kernel::content::{Candidate, InstallCheck, PackDecl, SourceDecl};
use kernel::{
    Chain, GuestError, HostCalls, Limits, PluginError, Plugins, Provider, Providers, Reply,
    Sandbox, SandboxError, Settled,
};
use proto::content::{ContentDone, ContentKind, ContentListResult, InstalledContent, SearchResult};
use proto::error::{EntryKind, EntryTarget, ErrorInfo};
use proto::plugin::{Choice, EntryScope, PluginState};
use proto::provider::pack::{PackMember, PoolItem, WriteQuery};
use serde_json::{json, Value};

mod fixture {
    #[path = "files.rs"]
    pub mod files;
    #[path = "package.rs"]
    pub mod package;
    #[path = "service.rs"]
    pub mod service;
    #[path = "workspace.rs"]
    pub mod workspace;
}
use fixture::{files::Files, package::Package, service::service_guest, workspace::scratch};

const CONTENT: Package = Package {
    id: "content",
    name: "Content",
    provides: kernel::tables::content::PACKAGE,
};

const HOSTS: &str = "[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\"]\n";

#[derive(Default)]
struct Seen {
    sources: Mutex<Vec<(Provider, SourceDecl)>>,
    packs: Mutex<Vec<(Provider, PackDecl)>>,
}

impl Providers for Seen {
    fn flavors(&self, _: Provider, _: Vec<kernel::game::FlavorDecl>) {}

    fn java(&self, _: Provider, _: String) {}

    fn source(&self, provider: Provider, source: SourceDecl) {
        self.sources.lock().unwrap().push((provider, source));
    }

    fn pack(&self, provider: Provider, pack: PackDecl) {
        self.packs.lock().unwrap().push((provider, pack));
    }

    fn withdrawn(&self, _: &str) {}
}

#[derive(Default)]
struct Recording(Mutex<Vec<(&'static str, Vec<EntryTarget>)>>);

impl HostCalls for Recording {
    fn call<'a>(
        &'a self,
        _: &'a Chain,
        channel: &'static str,
        _: Value,
        touched: &'a [EntryTarget],
    ) -> Reply<'a> {
        Box::pin(async move {
            self.0.lock().unwrap().push((channel, touched.to_vec()));
            match channel {
                "content.search" => Ok(json!(SearchResult::default())),
                "server.content.list" => Ok(json!(ContentListResult {
                    items: vec![InstalledContent::default(); 2],
                    ..ContentListResult::default()
                })),
                "server.content.add" => Ok(json!(ContentDone {
                    items: vec![InstalledContent::default()],
                    ..ContentDone::default()
                })),
                other => Err(ErrorInfo::UnknownChannel {
                    channel: other.into(),
                }),
            }
        })
    }

    fn run_job<'a>(
        &'a self,
        chain: &'a Chain,
        channel: &'static str,
        params: Value,
        touched: &'a [EntryTarget],
    ) -> Reply<'a> {
        self.call(chain, channel, params, touched)
    }

    fn created<'a>(&'a self, _: &'a Chain, _: &'a [EntryTarget]) -> Settled<'a> {
        Box::pin(async {})
    }
}

fn plugins(home: &Path, calls: Option<Arc<dyn HostCalls>>) -> (Arc<Plugins>, Arc<Seen>) {
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Limits::default(),
    )
    .expect("sandbox")
    .with_services(Arc::new(Files(home.to_owned())));
    if let Some(calls) = calls {
        sandbox.set_calls(calls);
    }
    let plugins = Arc::new(
        Plugins::new(home, vec![Arc::new(CONTENT)], Some(Arc::new(sandbox)))
            .unwrap()
            .with_developer(true),
    );
    let seen = Arc::new(Seen::default());
    plugins.provide(seen.clone());
    (plugins, seen)
}

async fn install(
    plugins: &Plugins,
    home: &Path,
    id: &str,
    guest: &str,
    extra: &str,
    choice: Choice,
) {
    let dir = home.join("pkg").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.toml"),
        format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{extra}"),
    )
    .unwrap();
    std::fs::copy(service_guest(guest), dir.join("plugin.wasm")).unwrap();
    let inspection = plugins.inspect(&dir).await.unwrap();
    assert_eq!(
        inspection.grant.requires,
        ["hestia:content"],
        "using the package needs its provider"
    );
    let info = plugins
        .install(&dir, &inspection.approval_digest, choice)
        .await
        .unwrap();
    assert_eq!(info.state, PluginState::Enabled);
}

fn scope(ids: &[&str]) -> Choice {
    Choice {
        entries: EntryScope {
            all: ids.is_empty(),
            ids: ids.iter().map(|id| id.to_string()).collect(),
        },
        ..Choice::default()
    }
}

fn server(id: &str) -> EntryTarget {
    EntryTarget::new(EntryKind::Server, id)
}

#[tokio::test]
async fn a_content_provider_reaches_the_roster_and_its_imports_reach_the_router() {
    let home = tempfile::tempdir().unwrap();
    let calls = Arc::new(Recording::default());
    let (plugins, seen) = plugins(home.path(), Some(calls.clone()));
    install(&plugins, home.path(), "acme", "source", HOSTS, scope(&[])).await;

    let offered = seen.sources.lock().unwrap().clone();
    let [(provider, decl)] = offered.as_slice() else {
        panic!("one plugin offers a source");
    };
    assert_eq!((provider.plugin(), decl.id.as_str()), ("acme", "acme"));

    let hits = provider
        .search(&proto::content::SearchQuery {
            query: "sodium".into(),
            limit: 3,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(hits.hits[0].id, "sodium");
    assert_eq!(
        provider
            .content_versions(&Default::default())
            .await
            .unwrap()[0]
            .files[0]
            .artifact
            .filename,
        "acme.jar"
    );
    assert!(provider
        .resolve_url("https://acme.test/acme")
        .await
        .unwrap()
        .is_some());
    assert!(matches!(
        provider.resolve_url("https://acme.test/other").await,
        Err(PluginError::Call {
            source: SandboxError::Guest(GuestError::Unsupported),
            ..
        })
    ));
    assert!(matches!(
        provider.project("missing", None).await,
        Err(PluginError::Call {
            source: SandboxError::Guest(GuestError::NotFound(_)),
            ..
        })
    ));

    assert_eq!(provider.project("read:s1", None).await.unwrap().id, "2");
    assert_eq!(provider.project("install:s1", None).await.unwrap().id, "1");
    assert_eq!(
        *calls.0.lock().unwrap(),
        [
            ("content.search", vec![]),
            ("server.content.list", vec![server("s1")]),
            ("server.content.add", vec![server("s1")]),
        ]
    );
}

#[tokio::test]
async fn a_pack_provider_reaches_the_roster_and_reads_the_members_it_declared() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins(home.path(), None);
    install(&plugins, home.path(), "replay", "pack", HOSTS, scope(&[])).await;

    let offered = seen.packs.lock().unwrap().clone();
    let [(provider, decl)] = offered.as_slice() else {
        panic!("one plugin offers a pack format");
    };
    assert_eq!(decl.id, "replay");
    assert_eq!(decl.info.members, ["pack.json", "extras/*.txt"]);
    assert_eq!(decl.info.extension, "replay");

    let member = |text: &str| PackMember {
        path: "pack.json".into(),
        text: text.into(),
    };
    assert!(provider.pack_claims(&[member("name=a")]).await.unwrap());
    assert!(!provider.pack_claims(&[member("decline")]).await.unwrap());

    let read = provider
        .pack_read(&[member(
            "name=Cozy\nfile=mods/a.jar\ntree=overrides\nloader=loom",
        )])
        .await
        .unwrap();
    assert_eq!(read.pack.name, "Cozy");
    assert_eq!(read.pack.files[0].path, "mods/a.jar");
    assert_eq!(read.pack.loader.as_deref(), Some("loom"));
    assert_eq!(read.overrides.shared, ["overrides"]);

    let query = WriteQuery {
        files: vec!["config/a.toml".into()],
        content: vec![PoolItem {
            path: "mods/a.jar".into(),
            ..PoolItem::default()
        }],
        ..WriteQuery::default()
    };
    let written = provider.pack_write(&query).await.unwrap();
    assert_eq!(written.copies[0].archive_path, "overrides/config/a.toml");
}

#[tokio::test]
async fn a_providers_own_downloads_follow_its_hosts_and_a_malformed_manifest_fails_its_read() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins(home.path(), None);
    install(&plugins, home.path(), "acme", "source", HOSTS, scope(&[])).await;
    install(&plugins, home.path(), "replay", "pack", HOSTS, scope(&[])).await;
    let source = seen.sources.lock().unwrap()[0].0.clone();
    let pack = seen.packs.lock().unwrap()[0].0.clone();
    let member = |text: &str| PackMember {
        path: "pack.json".into(),
        text: text.into(),
    };

    for url in [
        "https://cdn.example.test/page.json",
        "https://evil.example.test/page.json",
    ] {
        assert!(
            source.project(&format!("fetch:{url}"), None).await.is_err(),
            "{url}: the granted host takes no unhashed file, the other is not granted at all"
        );
        assert!(
            pack.pack_read(&[member(&format!("name=a\nfetch={url}"))])
                .await
                .is_err(),
            "{url}"
        );
    }

    let delegated = |manifest: &str| format!("name=a\ndelegate\nmanifest={manifest}");
    assert!(pack
        .pack_read(&[member(&delegated(r#"{"files":[]}"#))])
        .await
        .unwrap()
        .resolve
        .is_some());
    assert!(matches!(
        pack.pack_read(&[member(&delegated("not json"))]).await,
        Err(PluginError::Call {
            source: SandboxError::Guest(GuestError::Invalid(_)),
            ..
        })
    ));
}

#[tokio::test]
async fn a_provider_call_continues_the_chain_of_the_call_that_asked_for_it() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins(home.path(), None);
    install(&plugins, home.path(), "acme", "source", HOSTS, scope(&[])).await;
    let provider = seen.sources.lock().unwrap()[0].0.clone();
    let query = proto::content::SearchQuery::default();

    let from_elsewhere = Chain::default().enter("other").unwrap();
    assert!(from_elsewhere.scope(provider.search(&query)).await.is_ok());
    let from_itself = Chain::default().enter("acme").unwrap();
    assert!(
        from_itself.scope(provider.search(&query)).await.is_err(),
        "a plugin already waiting on this call is not asked again"
    );
}

fn check(entry: &str, project: &str) -> InstallCheck {
    InstallCheck {
        entry: server(entry),
        kind: ContentKind::Mod,
        items: vec![Candidate {
            project: project.into(),
            ..Candidate::default()
        }],
    }
}

fn changed(home: &Path, id: &str) -> Vec<String> {
    std::fs::read_to_string(kernel::sandbox_root(home).join(id).join("changed"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[tokio::test]
async fn the_install_hook_and_the_changed_event_reach_only_what_a_plugin_holds_in_scope() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, _) = plugins(home.path(), None);
    install(&plugins, home.path(), "ann", "guard", "", scope(&["x"])).await;
    let chain = Chain::default();

    let evil = plugins
        .before_content_install(check("x", "evil"), &chain)
        .await;
    let vetoed = evil.vetoed.expect("the veto stops the install");
    assert_eq!(
        (vetoed.plugin.as_str(), vetoed.reason.as_str()),
        ("ann", "no evil")
    );
    let risky = plugins
        .before_content_install(check("x", "risky"), &chain)
        .await;
    assert!(risky.vetoed.is_none());
    assert_eq!(risky.warnings[0].detail, "risky");
    let failing = plugins
        .before_content_install(check("x", "fail"), &chain)
        .await;
    assert_eq!(
        failing,
        Default::default(),
        "a plugin that fails is skipped"
    );
    let outside = plugins
        .before_content_install(check("y", "evil"), &chain)
        .await;
    assert_eq!(
        outside,
        Default::default(),
        "an entry outside its scope is never shown to it"
    );

    let skipped = plugins
        .before_content_install(check("x", "evil"), &chain.enter("ann").unwrap())
        .await;
    assert_eq!(
        skipped,
        Default::default(),
        "a plugin already in the call chain is not asked about its own install"
    );

    plugins.content_changed(EntryKind::Server, "x");
    plugins.content_changed(EntryKind::Server, "y");
    plugins.settle().await;
    assert_eq!(changed(home.path(), "ann"), ["x"]);

    let optional = "[permissions.\"content:guard\"]\noptional = true\n";
    install(&plugins, home.path(), "bob", "guard", optional, scope(&[])).await;
    let declined = plugins
        .before_content_install(check("z", "evil"), &chain)
        .await;
    assert!(
        declined.vetoed.is_none(),
        "content:read alone does not let a plugin hook an install"
    );
    plugins.content_changed(EntryKind::Server, "z");
    plugins.settle().await;
    assert_eq!(
        changed(home.path(), "bob"),
        ["z"],
        "it still hears the event"
    );

    plugins
        .set_permission("bob", "content:guard", true)
        .await
        .unwrap();
    let granted = plugins
        .before_content_install(check("z", "evil"), &chain)
        .await;
    assert_eq!(
        granted.vetoed.map(|said| said.plugin),
        Some("bob".to_owned())
    );
}
