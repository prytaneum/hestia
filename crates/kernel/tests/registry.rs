use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use kernel::{Builtin, Descriptor, Limits, PluginError, Plugins, Sandbox};
use proto::plugin::PluginState;

mod fixture {
    #[path = "files.rs"]
    pub mod files;
    #[path = "service.rs"]
    pub mod service;
    #[path = "workspace.rs"]
    pub mod workspace;
}
use fixture::{files::Files, service::service_guest, workspace::scratch};

type Log = Arc<Mutex<Vec<&'static str>>>;

struct Fake {
    descriptor: Descriptor,
    log: Log,
    broken: bool,
}

fn fake(id: &'static str, requires: &'static [&'static str], log: &Log) -> Fake {
    Fake {
        descriptor: Descriptor {
            id,
            name: id,
            requires,
            ..Descriptor::default()
        },
        log: log.clone(),
        broken: false,
    }
}

impl Builtin for Fake {
    fn descriptor(&self) -> Descriptor {
        self.descriptor
    }

    fn enable(&self) -> anyhow::Result<()> {
        if self.broken {
            anyhow::bail!("cannot start");
        }
        self.log.lock().unwrap().push(self.descriptor.id);
        Ok(())
    }

    fn disable(&self) {
        assert!(!self.broken, "a plugin that never enabled is not disabled");
    }
}

fn open(home: &std::path::Path, builtins: Vec<Arc<dyn Builtin>>) -> Result<Plugins, PluginError> {
    Plugins::new(home, builtins, None)
}

fn states(plugins: &Plugins) -> Vec<(String, PluginState)> {
    plugins
        .list()
        .into_iter()
        .map(|p| (p.id, p.state))
        .collect()
}

#[tokio::test]
async fn enable_and_disable_follow_dependencies_and_persist() {
    let dir = tempfile::tempdir().unwrap();
    let log = Log::default();
    let build = |log: &Log| -> Vec<Arc<dyn Builtin>> {
        vec![
            Arc::new(fake("extra", &["core"], log)),
            Arc::new(fake("core", &[], log)),
        ]
    };

    let plugins = open(dir.path(), build(&log)).unwrap();
    assert_eq!(*log.lock().unwrap(), ["core", "extra"]);
    assert!(plugins.is_enabled("extra"));

    let error = plugins.disable("core", false).await.unwrap_err();
    assert!(matches!(&error, PluginError::Required { dependents, .. } if dependents == &["extra"]));

    plugins.disable("extra", false).await.unwrap();
    plugins.disable("core", false).await.unwrap();
    assert!(!plugins.is_enabled("core"));

    log.lock().unwrap().clear();
    plugins.enable("extra").await.unwrap();
    assert_eq!(*log.lock().unwrap(), ["core", "extra"]);

    plugins.disable("extra", false).await.unwrap();
    log.lock().unwrap().clear();
    let restarted = open(dir.path(), build(&log)).unwrap();
    assert_eq!(*log.lock().unwrap(), ["core"]);
    assert_eq!(
        states(&restarted),
        [
            ("core".into(), PluginState::Enabled),
            ("extra".into(), PluginState::Disabled),
        ]
    );

    assert!(matches!(
        restarted.enable("nope").await,
        Err(PluginError::NotFound(_))
    ));
}

#[tokio::test]
async fn start_up_never_enables_what_the_user_turned_off() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plugins.json");
    let log = Log::default();
    let build = |log: &Log| -> Vec<Arc<dyn Builtin>> {
        vec![
            Arc::new(fake("core", &[], log)),
            Arc::new(fake("extra", &["core"], log)),
        ]
    };
    std::fs::write(&path, r#"{"disabled":["core"]}"#).unwrap();

    let plugins = open(dir.path(), build(&log)).unwrap();
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(
        states(&plugins),
        [
            ("core".into(), PluginState::Disabled),
            ("extra".into(), PluginState::Failed),
        ]
    );

    plugins.disable("extra", false).await.unwrap();
    let restarted = open(dir.path(), build(&log)).unwrap();
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(
        states(&restarted),
        [
            ("core".into(), PluginState::Disabled),
            ("extra".into(), PluginState::Disabled),
        ]
    );
}

#[tokio::test]
async fn a_busy_plugin_stops_none_of_its_cascade_and_a_failing_one_takes_its_dependents_down() {
    let dir = tempfile::tempdir().unwrap();
    let log = Log::default();
    let hosted = Arc::new(AtomicBool::new(true));
    let probe = {
        let hosted = hosted.clone();
        Arc::new(move |id: &str| id == "busy" && hosted.load(Ordering::SeqCst))
    };
    let build = || -> Vec<Arc<dyn Builtin>> {
        let mut broken = fake("broken", &[], &log);
        broken.broken = true;
        vec![
            Arc::new(fake("busy", &[], &log)),
            Arc::new(fake("dependent", &["busy"], &log)),
            Arc::new(broken),
            Arc::new(fake("child", &["broken"], &log)),
        ]
    };
    let plugins = open(dir.path(), build()).unwrap().with_host_work(probe);
    let expected = [
        ("busy".into(), PluginState::Enabled),
        ("dependent".into(), PluginState::Enabled),
        ("broken".into(), PluginState::Failed),
        ("child".into(), PluginState::Failed),
    ];

    assert!(matches!(
        plugins.disable("busy", true).await,
        Err(PluginError::Busy(id)) if id == "busy"
    ));
    assert_eq!(states(&plugins), expected);
    assert_eq!(states(&open(dir.path(), build()).unwrap()), expected);

    plugins.disable("broken", false).await.unwrap();
    assert_eq!(states(&plugins)[2].1, PluginState::Disabled);

    hosted.store(false, Ordering::SeqCst);
    plugins.disable("busy", true).await.unwrap();
}

#[tokio::test]
async fn an_admission_counts_its_owners_until_the_last_clone_drops() {
    let dir = tempfile::tempdir().unwrap();
    let log = Log::default();
    let plugins = open(
        dir.path(),
        vec![
            Arc::new(fake("one", &[], &log)),
            Arc::new(fake("two", &[], &log)),
        ],
    )
    .unwrap();
    plugins.disable("two", false).await.unwrap();

    assert!(matches!(
        plugins.admit(&["one", "two"]),
        Err(PluginError::NotEnabled(id)) if id == "two"
    ));
    plugins.disable("one", false).await.unwrap();
    plugins.enable("one").await.unwrap();

    let admission = plugins.admit(&["one"]).unwrap();
    let job = admission.clone();
    drop(admission);
    assert!(matches!(
        plugins.disable("one", false).await,
        Err(PluginError::Busy(id)) if id == "one"
    ));
    drop(job);
    plugins.disable("one", false).await.unwrap();
    assert!(matches!(
        plugins.admit(&["one"]),
        Err(PluginError::NotEnabled(id)) if id == "one"
    ));
}

#[test]
fn a_plugin_list_that_cannot_be_read_fails_the_start_and_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("plugins.json")).unwrap();

    let opened = open(dir.path(), Vec::new());

    assert!(matches!(opened, Err(PluginError::Load(_))));
    assert!(dir.path().join("plugins.json").is_dir());
}

#[tokio::test]
async fn a_platform_package_is_satisfied_by_the_host_alone_and_no_built_in_may_provide_it() {
    let home = tempfile::tempdir().unwrap();
    let log = Log::default();
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Limits::default(),
    )
    .unwrap()
    .with_services(Arc::new(Files(home.path().to_owned())));
    let plugins = Plugins::new(home.path(), Vec::new(), Some(Arc::new(sandbox)))
        .unwrap()
        .with_developer(true);

    let dir = home.path().join("pkg");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("plugin.toml"),
        "id = \"loom\"\nname = \"loom\"\nversion = \"0.1.0\"\n[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\"]\n",
    )
    .unwrap();
    std::fs::copy(service_guest("flavor"), dir.join("plugin.wasm")).unwrap();
    let inspection = plugins.inspect(&dir).await.unwrap();
    assert_eq!(inspection.grant.requires, ["hestia:game"]);
    let installed = plugins
        .install(&dir, &inspection.approval_digest, Default::default())
        .await
        .unwrap();
    assert_eq!(installed.state, PluginState::Enabled);
    assert!(installed.requires.is_empty());

    assert!(matches!(
        plugins.disable("hestia:game", true).await,
        Err(PluginError::NotFound(_))
    ));

    let claiming = Fake {
        descriptor: Descriptor {
            provides: Some("hestia:game"),
            ..fake("claim", &[], &log).descriptor
        },
        ..fake("claim", &[], &log)
    };
    let refused = open(home.path(), vec![Arc::new(claiming)]);
    assert!(
        matches!(refused, Err(PluginError::Invalid(reason)) if reason.contains("host provides"))
    );
}
