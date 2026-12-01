use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use kernel::content::{PackDecl, SourceDecl};
use kernel::game::{Arch, FlavorDecl, Os, Side};
use kernel::vetting::Policy;
use kernel::{
    Chain, GuestError, HostCalls, Limits, PluginError, Plugins, Provider, Providers, Reply,
    Sandbox, SandboxError, Settled,
};
use proto::error::{EntryTarget, ErrorInfo};
use proto::plugin::{Choice, EntryScope, PluginState};
use proto::process::ProcessInfo;
use reqwest::Url;
use serde_json::Value;
use tokio::sync::Notify;

mod fixture {
    #[path = "files.rs"]
    pub mod files;
    #[path = "service.rs"]
    pub mod service;
    #[path = "workspace.rs"]
    pub mod workspace;
}
use fixture::{files::Files, service::service_guest, workspace::scratch};

const HOSTS: &str = "[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\"]\n";

#[derive(Default)]
struct Seen {
    flavors: Mutex<Vec<(Provider, Vec<FlavorDecl>)>>,
    java: Mutex<Vec<(Provider, String)>>,
    sources: Mutex<Vec<(Provider, SourceDecl)>>,
    packs: Mutex<Vec<(Provider, PackDecl)>>,
    withdrawn: Mutex<Vec<String>>,
}

impl Providers for Seen {
    fn flavors(&self, provider: Provider, flavors: Vec<FlavorDecl>) {
        self.flavors.lock().unwrap().push((provider, flavors));
    }

    fn java(&self, provider: Provider, id: String) {
        self.java.lock().unwrap().push((provider, id));
    }

    fn source(&self, provider: Provider, source: SourceDecl) {
        self.sources.lock().unwrap().push((provider, source));
    }

    fn pack(&self, provider: Provider, pack: PackDecl) {
        self.packs.lock().unwrap().push((provider, pack));
    }

    fn withdrawn(&self, plugin: &str) {
        self.withdrawn.lock().unwrap().push(plugin.to_owned());
    }
}

fn plugins(home: &Path) -> (Arc<Plugins>, Arc<Seen>) {
    plugins_over(home, None)
}

fn plugins_over(home: &Path, calls: Option<Arc<dyn HostCalls>>) -> (Arc<Plugins>, Arc<Seen>) {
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
        Plugins::new(home, Vec::new(), Some(Arc::new(sandbox)))
            .unwrap()
            .with_developer(true),
    );
    let seen = Arc::new(Seen::default());
    plugins.provide(seen.clone());
    (plugins, seen)
}

async fn install(plugins: &Plugins, home: &Path, id: &str, guest: &str) {
    install_with(plugins, home, id, guest, HOSTS).await;
}

async fn install_with(plugins: &Plugins, home: &Path, id: &str, guest: &str, extra: &str) {
    let dir = home.join("pkg").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.toml"),
        format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{extra}"),
    )
    .unwrap();
    std::fs::copy(service_guest(guest), dir.join("plugin.wasm")).unwrap();
    let inspection = plugins.inspect(&dir).await.unwrap();
    let info = plugins
        .install(&dir, &inspection.approval_digest, Choice::default())
        .await
        .unwrap();
    assert_eq!(info.state, PluginState::Enabled);
}

fn allows(policy: &Policy, url: &str) -> bool {
    policy.vet(&Url::parse(url).unwrap(), false).is_ok()
}

#[tokio::test]
async fn a_flavor_provider_reaches_the_roster_while_enabled() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins(home.path());
    install(&plugins, home.path(), "flavor", "flavor").await;

    let offered = seen.flavors.lock().unwrap().clone();
    let [(provider, decls)] = offered.as_slice() else {
        panic!("one plugin offers flavors");
    };
    assert_eq!(provider.plugin(), "flavor");
    assert_eq!(
        decls.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(),
        ["loom", "slate"]
    );
    assert_eq!(decls[1].platforms, [Os::Linux, Os::Windows]);

    let versions = provider.versions("loom").await.unwrap();
    assert_eq!(versions[0].id, "1.21");
    let from_itself = Chain::default().enter("flavor").unwrap();
    assert!(
        from_itself.scope(provider.versions("loom")).await.is_err(),
        "a plugin already waiting on this call is not asked again"
    );
    assert!(matches!(
        provider.versions("nope").await,
        Err(PluginError::Call {
            source: SandboxError::Guest(GuestError::NotFound(_)),
            ..
        })
    ));

    let plan = provider
        .install_plan(
            "loom",
            Side::Server,
            "1.21",
            None,
            &["loom-server.jar".into()],
        )
        .await
        .unwrap();
    assert_eq!(plan[0].path, "loom-server.jar");
    plugins.disable("flavor", false).await.unwrap();
    assert_eq!(*seen.withdrawn.lock().unwrap(), ["flavor"]);
    assert!(matches!(
        provider.versions("loom").await,
        Err(PluginError::NotEnabled(_))
    ));
    plugins.enable("flavor").await.unwrap();
    assert_eq!(seen.flavors.lock().unwrap().len(), 2, "offered again");
}

#[tokio::test]
async fn a_java_provider_reaches_the_roster_and_resolves_for_the_host_platform() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins(home.path());
    install(&plugins, home.path(), "acme", "java").await;

    let offered = seen.java.lock().unwrap().clone();
    let [(provider, id)] = offered.as_slice() else {
        panic!("one plugin offers Java");
    };
    assert_eq!(id, "acme");
    assert_eq!(provider.java_releases().await.unwrap()[0].major, 21);
    let from_itself = Chain::default().enter("acme").unwrap();
    assert!(
        from_itself.scope(provider.java_releases()).await.is_err(),
        "a plugin already waiting on this call is not asked again"
    );
    let package = provider
        .java_resolve(21, Os::Linux, Arch::X64)
        .await
        .unwrap();
    assert_eq!(package.release_name, "acme-21-linux-x64");
    assert!(matches!(
        provider.java_resolve(8, Os::Linux, Arch::X64).await,
        Err(PluginError::Call {
            source: SandboxError::Guest(GuestError::NotFound(_)),
            ..
        })
    ));

    plugins.disable("acme", false).await.unwrap();
    assert_eq!(*seen.withdrawn.lock().unwrap(), ["acme"]);
}

#[tokio::test]
async fn a_changed_optional_grant_reaches_the_policy_the_host_holds() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins(home.path());
    let optional = format!("{HOSTS}optional = true\n");
    install_with(&plugins, home.path(), "flavor", "flavor", &optional).await;
    let url = "https://cdn.example.test/loom.jar";
    assert!(!allows(&seen.flavors.lock().unwrap()[0].0.policy(), url));

    plugins
        .set_permission("flavor", "network:connect", true)
        .await
        .unwrap();
    let offered = seen.flavors.lock().unwrap().clone();
    assert_eq!(offered.len(), 2, "offered again by the relinked plugin");
    assert_eq!(offered[1].1.len(), 2, "still its flavors");
    assert!(allows(&offered[1].0.policy(), url));
    assert!(offered[1].0.versions("loom").await.is_ok());
}

#[derive(Default)]
struct Scripted {
    hold: Arc<AtomicBool>,
    held: Arc<Notify>,
}

impl Scripted {
    fn processes() -> Value {
        let ids = [
            "server-s1",
            "server-s2",
            "instance-i1_1",
            "instance-i2_1",
            "content-42",
        ];
        serde_json::to_value(
            ids.map(|id| ProcessInfo {
                id: id.into(),
                ..ProcessInfo::default()
            })
            .to_vec(),
        )
        .unwrap()
    }
}

impl HostCalls for Scripted {
    fn call<'a>(
        &'a self,
        _: &'a Chain,
        channel: &'static str,
        _: Value,
        _: &'a [EntryTarget],
    ) -> Reply<'a> {
        Box::pin(async move {
            if self.hold.swap(false, Ordering::SeqCst) {
                self.held.notify_one();
                std::future::pending::<()>().await;
            }
            match channel {
                "process.list" => Ok(Scripted::processes()),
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

#[tokio::test]
async fn a_plugin_sees_only_the_processes_of_the_entries_in_its_scope() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, seen) = plugins_over(home.path(), Some(Arc::new(Scripted::default())));
    install_with(&plugins, home.path(), "tracked", "tracked", "").await;
    let provider = seen.flavors.lock().unwrap()[0].0.clone();
    let tracked = || async {
        provider
            .versions("t")
            .await
            .unwrap()
            .into_iter()
            .map(|version| version.id)
            .collect::<Vec<_>>()
    };
    assert!(tracked().await.is_empty(), "no entry is in scope yet");

    let scope = EntryScope {
        all: false,
        ids: vec!["s1".into(), "i1".into()],
    };
    plugins.set_entries("tracked", scope).await.unwrap();
    assert_eq!(tracked().await, ["server-s1", "instance-i1_1"]);

    let all = EntryScope {
        all: true,
        ids: Vec::new(),
    };
    plugins.set_entries("tracked", all).await.unwrap();
    assert_eq!(
        tracked().await,
        ["server-s1", "server-s2", "instance-i1_1", "instance-i2_1"],
        "a process that is no entry's is never listed"
    );
}

#[tokio::test]
async fn a_provider_call_counts_as_running_and_calls_on_one_plugin_may_overlap() {
    let home = tempfile::tempdir().unwrap();
    let calls = Scripted {
        hold: Arc::new(AtomicBool::new(true)),
        ..Scripted::default()
    };
    let held = calls.held.clone();
    let (plugins, seen) = plugins_over(home.path(), Some(Arc::new(calls)));
    install_with(&plugins, home.path(), "tracked", "tracked", "").await;
    let provider = seen.flavors.lock().unwrap()[0].0.clone();

    let mut slow = Box::pin(provider.versions("t"));
    tokio::select! {
        _ = &mut slow => panic!("it waits on the host"),
        () = held.notified() => {}
    }
    provider
        .versions("t")
        .await
        .expect("a second call runs beside the first");
    assert!(matches!(
        plugins.disable("tracked", false).await,
        Err(PluginError::Busy(_))
    ));
    drop(slow);
    plugins.disable("tracked", false).await.unwrap();
}
