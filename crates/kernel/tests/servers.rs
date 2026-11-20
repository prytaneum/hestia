use std::path::Path;
use std::sync::{Arc, Mutex};

use kernel::{
    Chain, HostCalls, Invocation, Limits, PackageError, PluginError, Plugins, Reply, Sandbox,
    Settled, Shape,
};
use proto::error::{EntryTarget, ErrorInfo};
use proto::plugin::{Choice, PluginState};
use serde_json::{json, Value};

#[allow(dead_code)]
mod fixture;
use fixture::{scratch, service_guest, wasm, Files, Servers, SERVERS_COMMANDS, SERVERS_MANIFEST};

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
    let plugins = Plugins::new(home, vec![Arc::new(Servers)], Some(Arc::new(sandbox)))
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
        ..Choice::default()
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
    std::fs::read_to_string(kernel::sandbox_root(home).join(id).join(command)).unwrap()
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
}

#[tokio::test]
async fn a_task_needs_the_permission_its_action_uses_and_an_update_that_widens_the_jvm_scope_asks_again(
) {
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

    let shape = Shape::read(&wasm(service_guest("servers"))).unwrap();
    let manifest = |jvm: &str| {
        kernel::Manifest::parse(&format!(
            "id = \"w\"\nname = \"w\"\nversion = \"1\"\n{}",
            SERVERS_MANIFEST.replace("[\"-Xmx\", \"-XX:MaxGCPauseMillis\"]", jvm)
        ))
        .unwrap()
    };
    let table = plugins.table().clone();
    let derive = |jvm: &str| kernel::derive(&table, &manifest(jvm), &shape).unwrap();
    let before = derive("[\"-Xmx\"]");
    assert!(!kernel::widens(&before, &derive("[\"-Xmx\"]")));
    assert!(kernel::widens(&before, &derive("[\"-Xmx\", \"-Xms\"]")));
    assert!(!kernel::widens(&derive("[\"-Xmx\", \"-Xms\"]"), &before));
    assert!(matches!(
        kernel::derive(&table, &manifest("[\"-javaagent\"]"), &shape),
        Err(kernel::GrantError::Jvm { .. })
    ));
}
