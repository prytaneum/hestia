//! `hestia:instances` against a component that hooks `before-launch` and hears
//! the instance events: the hook may change only what its `jvm` grant lists and
//! its `process:spawn` grant pins, and an event reaches only the plugins that
//! have its instance in scope.

use std::path::Path;
use std::sync::Arc;

use kernel::instances::{Hooked, Vetoed, Wrapper};
use kernel::{instances, Builtin, Descriptor, Plugins, Sandbox, Table};
use proto::plugin::{Choice, EntryScope, PluginState};

#[allow(dead_code)]
mod fixture;
use fixture::{scratch, service_guest, Files};

struct Instances;

impl Builtin for Instances {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "instances",
            name: "Instances",
            provides: Some(instances::PACKAGE),
            requires: &[],
        }
    }

    fn table(&self) -> Option<Table> {
        Some(instances::table())
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}

fn plugins(home: &Path) -> Arc<Plugins> {
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Default::default(),
    )
    .expect("sandbox")
    .with_services(Arc::new(Files(home.to_owned())));
    Arc::new(
        Plugins::new(home, vec![Arc::new(Instances)], Some(Arc::new(sandbox)))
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
    install(&plugins, home.path(), "ann", PATCH, EntryScope::default()).await;

    let adjusted = plugins.before_launch("ok").await;
    assert_eq!(adjusted.jvm, ["-Xmx4G"]);
    for refused in ["ungranted", "value", "both"] {
        assert_eq!(
            plugins.before_launch(refused).await,
            Hooked::default(),
            "{refused}: a setting outside the grant or the value rule leaves the hook skipped, whole"
        );
    }
    assert_eq!(
        plugins.before_launch("veto").await,
        Hooked {
            vetoed: Some(Vetoed {
                plugin: "ann".into(),
                reason: "not tonight".into()
            }),
            ..Hooked::default()
        }
    );
    assert!(plugins
        .list()
        .iter()
        .all(|plugin| plugin.id == "instances" || plugin.state == PluginState::Enabled));
}

#[tokio::test]
async fn a_wrapper_needs_process_spawn_and_the_program_that_was_approved() {
    let home = tempfile::tempdir().unwrap();
    let apart = tempfile::tempdir().unwrap();
    let tool = apart
        .path()
        .join(if cfg!(windows) { "tool.exe" } else { "tool" });
    std::fs::write(&tool, b"v1").unwrap();
    let plugins = plugins(home.path());
    let spawn = format!(
        "{PATCH}[permissions.\"process:spawn\"]\nprograms = [{{ path = '{}', args = ['--wrapped'] }}]\n",
        tool.display()
    );
    for id in ["ann", "bob"] {
        std::fs::write(
            data(home.path(), id).join("wrapper"),
            tool.to_str().unwrap(),
        )
        .unwrap();
    }
    install(&plugins, home.path(), "ann", PATCH, EntryScope::default()).await;
    install_guest(
        &plugins,
        home.path(),
        ("bob", "wrapper"),
        &spawn,
        EntryScope::default(),
    )
    .await;

    assert_eq!(
        plugins.before_launch("wrap").await.wrappers,
        [Wrapper {
            path: tool.to_str().unwrap().to_owned(),
            args: vec!["--wrapped".into()]
        }],
        "ann holds no process:spawn, so only bob's wrapper is taken"
    );

    std::fs::write(&tool, b"v2").unwrap();
    assert_eq!(
        plugins.before_launch("wrap").await,
        Hooked::default(),
        "a program that is not the one approved is not taken"
    );
}

#[tokio::test]
async fn an_instance_event_reaches_only_the_plugins_that_have_it_in_scope() {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    install(&plugins, home.path(), "ann", PATCH, only(&["x"])).await;
    let everything = EntryScope {
        all: true,
        ids: Vec::new(),
    };
    install(&plugins, home.path(), "bob", PATCH, everything).await;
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
