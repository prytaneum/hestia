//! `hestia:instances` against a component that hooks `before-launch` and hears
//! the instance events: the hook may change only what its `jvm` grant lists and
//! its `process:spawn` grant pins, and an event reaches only the plugins that
//! have its instance in scope.

use std::path::Path;
use std::sync::Arc;

use kernel::instances::{Hooked, Vetoed};
use kernel::{Chain, HostCalls, Plugins, Reply, Sandbox, Settled};
use proto::error::{EntryTarget, ErrorInfo};
use proto::plugin::{Choice, EntryScope, PluginState};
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

const INSTANCES: Package = Package {
    id: "instances",
    name: "Instances",
    provides: kernel::tables::instances::PACKAGE,
};

fn plugins(home: &Path) -> Arc<Plugins> {
    plugins_over(home, None)
}

fn plugins_over(home: &Path, calls: Option<Arc<dyn HostCalls>>) -> Arc<Plugins> {
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Default::default(),
    )
    .expect("sandbox")
    .with_services(Arc::new(Files(home.to_owned())));
    if let Some(calls) = calls {
        sandbox.set_calls(calls);
    }
    Arc::new(
        Plugins::new(home, vec![Arc::new(INSTANCES)], Some(Arc::new(sandbox)))
            .unwrap()
            .with_developer(true),
    )
}

async fn install(plugins: &Plugins, home: &Path, id: &str, extra: &str, entries: EntryScope) {
    install_guest(plugins, home, (id, "launch"), extra, entries).await
}

async fn install_guest(
    plugins: &Plugins,
    home: &Path,
    (id, guest): (&str, &str),
    extra: &str,
    entries: EntryScope,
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
    assert_eq!(inspection.grant.requires, ["hestia:instances"]);
    let choice = Choice {
        entries,
        ..Choice::default()
    };
    let info = plugins
        .install(&dir, &inspection.approval_digest, choice)
        .await
        .unwrap();
    assert_eq!(info.state, PluginState::Enabled);
}

fn data(home: &Path, id: &str) -> std::path::PathBuf {
    let dir = kernel::sandbox_root(home).join(id);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn only(ids: &[&str]) -> EntryScope {
    EntryScope {
        all: false,
        ids: ids.iter().map(|id| id.to_string()).collect(),
    }
}

fn everything() -> EntryScope {
    EntryScope {
        all: true,
        ids: Vec::new(),
    }
}

fn noted(home: &Path, id: &str, file: &str) -> Vec<String> {
    std::fs::read_to_string(data(home, id).join(file))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

const PATCH: &str = "[permissions.\"instances:patch\"]\njvm = [\"-Xmx\"]\n";

#[tokio::test]
async fn a_launch_hook_changes_only_what_its_jvm_grant_lists_and_the_allowlist_accepts() {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    install(&plugins, home.path(), "ann", PATCH, everything()).await;

    let adjusted = plugins.before_launch("ok", &Chain::default()).await;
    assert_eq!(adjusted.jvm, ["-Xmx4G"]);
    for refused in ["ungranted", "value", "both", "twice"] {
        assert!(
            unchanged(&plugins.before_launch(refused, &Chain::default()).await),
            "{refused}: a setting outside the grant or the value rule, or named twice, leaves the hook skipped, whole"
        );
    }
    let vetoed = plugins.before_launch("veto", &Chain::default()).await;
    assert_eq!(
        vetoed.vetoed,
        Some(Vetoed {
            plugin: "ann".into(),
            reason: format!("nottonight{}", "!".repeat(190))
        }),
        "a reason loses its control characters and is cut at 200"
    );

    plugins.set_entries("ann", only(&["ok"])).await.unwrap();
    assert_eq!(
        plugins.before_launch("ok", &Chain::default()).await.jvm,
        ["-Xmx4G"]
    );
    assert!(
        unchanged(&plugins.before_launch("veto", &Chain::default()).await),
        "an instance outside the plugin's entries scope does not ask its hook"
    );
}

#[tokio::test]
async fn a_plugin_already_in_the_chain_of_a_launch_is_not_asked_again() {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    install(&plugins, home.path(), "ann", PATCH, everything()).await;

    let asked_by_ann = Chain::default().enter("ann").unwrap();
    assert!(unchanged(&plugins.before_launch("ok", &asked_by_ann).await));
}

#[tokio::test]
async fn a_wrapper_needs_process_spawn_its_wrapper_mark_and_the_program_that_was_approved() {
    let home = tempfile::tempdir().unwrap();
    let apart = tempfile::tempdir().unwrap();
    let tool = apart
        .path()
        .join(if cfg!(windows) { "tool.exe" } else { "tool" });
    std::fs::write(&tool, b"v1").unwrap();
    let plugins = plugins(home.path());
    let spawn = |mark: &str| {
        format!(
            "{PATCH}[permissions.\"process:spawn\"]\nprograms = [{{ path = '{}', args = ['--wrapped']{mark} }}]\n",
            tool.display()
        )
    };
    for id in ["ann", "bob", "cyd"] {
        std::fs::write(
            data(home.path(), id).join("wrapper"),
            tool.to_str().unwrap(),
        )
        .unwrap();
    }
    install(&plugins, home.path(), "ann", PATCH, everything()).await;
    install_guest(
        &plugins,
        home.path(),
        ("cyd", "wrapper"),
        &spawn(""),
        everything(),
    )
    .await;
    let chain = Chain::default();
    assert!(
        unchanged(&plugins.before_launch("wrap", &chain).await),
        "a program not marked a wrapper may run, but never run the game"
    );

    install_guest(
        &plugins,
        home.path(),
        ("bob", "wrapper"),
        &spawn(", wrapper = true"),
        everything(),
    )
    .await;
    let wrapped = |hooked: Hooked| {
        hooked
            .wrappers
            .into_iter()
            .map(|wrapper| (wrapper.path, wrapper.args))
            .collect::<Vec<_>>()
    };
    let bobs = (
        tool.to_str().unwrap().to_owned(),
        vec!["--wrapped".to_owned()],
    );
    assert_eq!(
        wrapped(plugins.before_launch("wrap", &chain).await),
        std::slice::from_ref(&bobs),
        "ann holds no process:spawn and cyd's is no wrapper; bob's is"
    );

    let second = apart.path().join(if cfg!(windows) {
        "second.exe"
    } else {
        "second"
    });
    std::fs::write(&second, b"v1").unwrap();
    std::fs::write(
        data(home.path(), "dee").join("wrapper"),
        second.to_str().unwrap(),
    )
    .unwrap();
    let dees = format!(
        "{PATCH}[permissions.\"process:spawn\"]\nprograms = [{{ path = '{}', args = [], wrapper = true }}]\n",
        second.display()
    );
    install_guest(
        &plugins,
        home.path(),
        ("dee", "wrapper"),
        &dees,
        everything(),
    )
    .await;
    let dees = (second.to_str().unwrap().to_owned(), Vec::<String>::new());
    assert_eq!(
        wrapped(plugins.before_launch("wrap", &chain).await),
        [bobs, dees.clone()],
        "every wrapper is taken, in plugin-id order"
    );

    std::fs::write(&tool, b"v2").unwrap();
    assert_eq!(
        wrapped(plugins.before_launch("wrap", &chain).await),
        [dees],
        "a program that is not the one approved is not taken"
    );
}

fn unchanged(hooked: &Hooked) -> bool {
    hooked.jvm.is_empty() && hooked.wrappers.is_empty() && hooked.vetoed.is_none()
}

#[tokio::test]
async fn an_instance_event_reaches_only_the_plugins_that_have_it_in_scope() {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    install(&plugins, home.path(), "ann", PATCH, only(&["x"])).await;
    install(&plugins, home.path(), "bob", PATCH, everything()).await;
    install(&plugins, home.path(), "cyd", PATCH, only(&["y"])).await;

    plugins.instance_launched("x", "x-1");
    plugins.instance_launched("y", "y-1");
    plugins.instance_exited("z", "z-1", 90);
    plugins.instance_changed("x");
    plugins.settle().await;
    let heard = |id: &str, file: &str| noted(home.path(), id, file);
    assert_eq!(heard("ann", "launched"), ["x:x-1"]);
    assert_eq!(heard("bob", "launched"), ["x:x-1", "y:y-1"]);
    assert_eq!(heard("cyd", "launched"), ["y:y-1"]);
    assert_eq!(heard("bob", "exited"), ["z:90"]);
    assert!(heard("ann", "exited").is_empty() && heard("cyd", "exited").is_empty());
    assert_eq!(heard("ann", "changed"), ["x"]);
    assert_eq!(heard("bob", "changed"), ["x"]);
    assert!(heard("cyd", "changed").is_empty());
}

#[derive(Default)]
struct Scoping {
    plugins: std::sync::OnceLock<Arc<Plugins>>,
}

impl Scoping {
    fn ids(touched: &[EntryTarget]) -> Vec<String> {
        touched
            .iter()
            .map(|target| match target.entry.as_str() {
                "ex" => "x".to_owned(),
                "why" => "y".to_owned(),
                other => other.to_owned(),
            })
            .collect()
    }
}

impl HostCalls for Scoping {
    fn call<'a>(
        &'a self,
        chain: &'a Chain,
        channel: &'static str,
        _: Value,
        touched: &'a [EntryTarget],
    ) -> Reply<'a> {
        Box::pin(async move {
            let ids = Scoping::ids(touched);
            kernel::entries::guard(self.plugins.get().unwrap(), chain, channel, &ids)?;
            match channel {
                "instance.list" => Ok(json!([
                    { "id": "x", "name": "ex" },
                    { "id": "y", "name": "why" }
                ])),
                "instance.info" => Ok(json!({ "id": ids[0] })),
                "instance.create" => Ok(json!({ "id": "z", "name": "zed" })),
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

    fn created<'a>(&'a self, chain: &'a Chain, created: &'a [EntryTarget]) -> Settled<'a> {
        Box::pin(async move {
            kernel::entries::record(self.plugins.get().unwrap(), chain, &Scoping::ids(created))
                .await;
        })
    }
}

#[tokio::test]
async fn a_plugin_scoped_to_one_instance_reaches_only_that_one_through_every_call() {
    let home = tempfile::tempdir().unwrap();
    let scoping = Arc::new(Scoping::default());
    let plugins = plugins_over(home.path(), Some(scoping.clone()));
    scoping.plugins.set(plugins.clone()).ok();
    let access = format!(
        "{PATCH}[permissions.\"instances:read\"]\n[permissions.\"instances:manage\"]\n[permissions.\"instances:launch\"]\n"
    );
    let table = [
        ("list", "ok:x"),
        ("info:ex", "ok:x"),
        ("info:y", "denied:instances:read"),
        ("worlds:y", "denied:instances:read"),
        ("servers:why", "denied:instances:read"),
        ("screenshots:y", "denied:instances:read"),
        ("rename:y", "denied:instances:manage"),
        ("remove:y", "denied:instances:manage"),
        ("config-get:y", "denied:instances:manage"),
        ("config-set:y", "denied:instances:manage"),
        ("update:y", "denied:instances:manage"),
        ("launch:y", "denied:instances:launch"),
        ("stop:y", "denied:instances:launch"),
        ("info:z", "denied:instances:read"),
        ("create:zed", "ok:z"),
        ("info:z", "ok:z"),
    ];
    let driven: Vec<&str> = ["x"]
        .into_iter()
        .chain(table.iter().map(|(command, _)| *command))
        .collect();
    install_guest(
        &plugins,
        home.path(),
        ("ann", "reader"),
        &access,
        only(&driven),
    )
    .await;
    let ask = |command: &str| {
        let plugins = plugins.clone();
        let command = command.to_owned();
        async move {
            plugins
                .before_launch(&command, &Chain::default())
                .await
                .vetoed
                .map(|vetoed| vetoed.reason)
        }
    };
    for (command, answer) in table {
        assert_eq!(ask(command).await.as_deref(), Some(answer), "{command}");
    }
}
