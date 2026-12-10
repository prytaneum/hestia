use std::path::Path;
use std::sync::{Arc, Mutex};

use host::{
    Chain, HostCalls, Invocation, Limits, PackageError, PluginError, Plugins, Reply, Sandbox,
    Settled,
};
use proto::error::{EntryTarget, ErrorInfo};
use proto::plugin::{Choice, EntryScope, PluginState};
use proto::server::TaskAction;
use serde_json::{json, Value};

mod fixture {
    #[path = "files.rs"]
    pub mod files;
    #[path = "package.rs"]
    pub mod package;
    #[path = "servers.rs"]
    pub mod servers;
    #[path = "service.rs"]
    pub mod service;
    #[path = "workspace.rs"]
    pub mod workspace;
}
use fixture::{
    files::Files,
    package::Package,
    servers::{SERVERS_COMMANDS, SERVERS_MANIFEST},
    service::service_guest,
    workspace::scratch,
};

const SERVERS: Package = Package {
    id: "servers",
    name: "Servers",
    provides: kernel::grant::tables::servers::PACKAGE,
};

#[derive(Default)]
struct Router(Mutex<Vec<(&'static str, Value)>>);

impl Router {
    fn paths(&self, channel: &str) -> Vec<String> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|(seen, _)| *seen == channel)
            .filter_map(|(_, params)| params["path"].as_str().map(str::to_owned))
            .collect()
    }

    fn channels(&self) -> Vec<&'static str> {
        self.0.lock().unwrap().iter().map(|(c, _)| *c).collect()
    }

    fn answer(&self, channel: &'static str, params: Value) -> Result<Value, ErrorInfo> {
        self.0.lock().unwrap().push((channel, params.clone()));
        match channel {
            "server.task.save" => Ok(params["task"].clone()),
            "server.files.read" => Ok(json!({ "content": "x" })),
            "server.files.write" => Ok(json!({})),
            "server.backup.create" | "server.backup.restore" => Ok(
                json!({ "backup": { "id": "b1", "kind": "manual", "createdUnix": 1, "size": 2 } }),
            ),
            "server.command" => Ok(json!({ "response": "" })),
            other => Err(ErrorInfo::UnknownChannel {
                channel: other.to_owned(),
            }),
        }
    }
}

impl HostCalls for Router {
    fn call<'a>(
        &'a self,
        _: &'a Chain,
        channel: &'static str,
        params: Value,
        _: &'a [EntryTarget],
    ) -> Reply<'a> {
        Box::pin(async move { self.answer(channel, params) })
    }

    fn run_job<'a>(
        &'a self,
        _: &'a Chain,
        channel: &'static str,
        params: Value,
        _: &'a [EntryTarget],
    ) -> Reply<'a> {
        Box::pin(async move { self.answer(channel, params) })
    }

    fn created<'a>(&'a self, _: &'a Chain, _: &'a [EntryTarget]) -> Settled<'a> {
        Box::pin(async {})
    }
}

fn plugins(home: &Path) -> (Plugins, Arc<Router>) {
    let router = Arc::new(Router::default());
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Limits::default(),
    )
    .expect("sandbox")
    .with_services(Arc::new(Files(home.to_owned())));
    sandbox.set_calls(router.clone());
    let plugins = Plugins::new(home, vec![Arc::new(SERVERS)], Some(Arc::new(sandbox)))
        .unwrap()
        .with_developer(true);
    (plugins, router)
}

fn package(home: &Path, id: &str) -> std::path::PathBuf {
    let dir = home.join("pkg").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.toml"),
        format!(
            "id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{}{}",
            SERVERS_MANIFEST,
            SERVERS_COMMANDS
                .iter()
                .map(|name| format!("[[commands]]\nname = \"{name}\"\n"))
                .collect::<String>()
        ),
    )
    .unwrap();
    std::fs::copy(service_guest("servers"), dir.join("plugin.wasm")).unwrap();
    dir
}

async fn install(plugins: &Plugins, home: &Path, id: &str, optional: &[&str]) {
    let dir = package(home, id);
    let inspection = plugins.inspect(&dir).await.unwrap();
    let choice = Choice {
        optional: optional.iter().map(|p| p.to_string()).collect(),
        entries: EntryScope {
            all: true,
            ids: Vec::new(),
        },
    };
    let info = plugins
        .install(&dir, &inspection.approval_digest, choice)
        .await
        .unwrap();
    assert_eq!(info.state, PluginState::Enabled);
}

async fn run(plugins: &Plugins, home: &Path, id: &str, command: &str) -> String {
    plugins
        .run_command(id, command, "{}", Invocation::default())
        .await
        .unwrap();
    std::fs::read_to_string(host::sandbox_root(home).join(id).join(command)).unwrap()
}

#[tokio::test]
async fn a_plugin_uses_the_servers_package_only_as_far_as_it_was_granted() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, router) = plugins(home.path());
    let dir = package(home.path(), "lean");
    let inspection = plugins.inspect(&dir).await.unwrap();
    assert_eq!(inspection.grant.requires, ["hestia:servers"]);

    plugins.disable("servers", false).await.unwrap();
    assert!(matches!(
        plugins.install(&dir, &inspection.approval_digest, Choice::default()).await,
        Err(PluginError::Package(PackageError::Unprovided(package))) if package == "hestia:servers"
    ));
    plugins.enable("servers").await.unwrap();
    install(&plugins, home.path(), "lean", &[]).await;
    let (home, plugins) = (home.path(), &plugins);

    assert_eq!(run(plugins, home, "lean", "backup").await, "ok");
    assert_eq!(
        run(plugins, home, "lean", "restore").await,
        "denied servers:restore"
    );
    assert_eq!(
        run(plugins, home, "lean", "say").await,
        "denied servers:console"
    );
    assert_eq!(
        run(plugins, home, "lean", "save-restart-task").await,
        "denied servers:control"
    );
    assert_eq!(
        run(plugins, home, "lean", "save-command-task").await,
        "denied servers:console"
    );
    assert_eq!(
        run(plugins, home, "lean", "save-backup-task").await,
        "denied servers:restore"
    );
    assert_eq!(router.channels(), ["server.backup.create"]);

    assert_eq!(
        run(plugins, home, "lean", "files-ok").await,
        "read ok; write ok"
    );
    assert_eq!(router.paths("server.files.read"), ["mods/x.cfg"]);
    assert_eq!(router.paths("server.files.write"), ["mods/x.cfg"]);
    for refused in ["files-outside", "files-escape", "files-secret"] {
        assert_eq!(
            run(plugins, home, "lean", refused).await,
            "read denied servers:files-read; write denied servers:files",
            "{refused}"
        );
    }
    assert_eq!(
        router.channels(),
        [
            "server.backup.create",
            "server.files.read",
            "server.files.write"
        ],
        "a refused path never reaches the router"
    );

    let hooked = |server: &'static str| async move {
        plugins.before_server_start(server, &Chain::default()).await
    };
    assert_eq!(hooked("ok").await.jvm, ["-Xmx4G"]);
    assert_eq!(hooked("pause").await.jvm, ["-XX:MaxGCPauseMillis=200"]);
    for refused in ["outside", "agent", "value"] {
        assert!(hooked(refused).await.jvm.is_empty(), "{refused}");
    }
    let vetoed = hooked("veto").await.vetoed.expect("a veto");
    assert_eq!(
        (vetoed.plugin.as_str(), vetoed.reason.as_str()),
        ("lean", "no")
    );

    let ids = |ids: &[&str]| EntryScope {
        all: false,
        ids: ids.iter().map(|id| id.to_string()).collect(),
    };
    plugins.set_entries("lean", ids(&["ok"])).await.unwrap();
    assert_eq!(hooked("ok").await.jvm, ["-Xmx4G"]);
    assert!(hooked("pause").await.jvm.is_empty());
    assert!(
        hooked("veto").await.vetoed.is_none(),
        "a server outside the plugin's entries scope does not ask its hook"
    );
}

#[tokio::test]
async fn a_saved_task_runs_only_while_its_plugin_still_holds_what_the_action_uses() {
    let home = tempfile::tempdir().unwrap();
    let (plugins, router) = plugins(home.path());
    install(
        &plugins,
        home.path(),
        "loud",
        &["servers:console", "servers:restore"],
    )
    .await;
    let (home, plugins) = (home.path(), &plugins);
    for task in ["save-command-task", "save-backup-task"] {
        assert_eq!(run(plugins, home, "loud", task).await, "ok", "{task}");
    }
    assert_eq!(router.channels(), ["server.task.save", "server.task.save"]);

    let may = |plugin: &str, action| plugins.may_run_task(plugin, "smp", action);
    assert!(may("loud", TaskAction::Command) && may("loud", TaskAction::Backup));
    assert!(
        !may("loud", TaskAction::Restart),
        "servers:control was never granted"
    );
    assert!(!may("ghost", TaskAction::Command), "not installed");

    plugins
        .set_permission("loud", "servers:console", false)
        .await
        .unwrap();
    assert!(!may("loud", TaskAction::Command), "revoked");
    assert!(may("loud", TaskAction::Backup));

    let elsewhere = EntryScope {
        all: false,
        ids: vec!["other".into()],
    };
    plugins.set_entries("loud", elsewhere).await.unwrap();
    assert!(!may("loud", TaskAction::Backup), "smp left its scope");

    plugins
        .set_entries(
            "loud",
            EntryScope {
                all: true,
                ids: Vec::new(),
            },
        )
        .await
        .unwrap();
    assert!(may("loud", TaskAction::Backup));
    plugins.disable("loud", false).await.unwrap();
    assert!(!may("loud", TaskAction::Backup), "disabled");
}
