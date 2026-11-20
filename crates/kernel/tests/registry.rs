//! The plugin registry driven by test built-ins. Production registers none yet,
//! so these live here rather than in the release binary.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use kernel::{Builtin, Descriptor, PluginError, Plugins};
use proto::plugin::PluginState;

type Log = Arc<Mutex<Vec<&'static str>>>;

struct Fake {
    descriptor: Descriptor,
    log: Log,
    busy: AtomicBool,
    broken: bool,
}

fn fake(id: &'static str, requires: &'static [&'static str], log: &Log) -> Fake {
    Fake {
        descriptor: Descriptor {
            id,
            name: id,
            provides: None,
            requires,
        },
        log: log.clone(),
        busy: AtomicBool::new(false),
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

    fn busy(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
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
    let busy = Arc::new(fake("busy", &[], &log));
    busy.busy.store(true, Ordering::SeqCst);
    let build = |busy: &Arc<Fake>| -> Vec<Arc<dyn Builtin>> {
        let mut broken = fake("broken", &[], &log);
        broken.broken = true;
        vec![
            busy.clone(),
            Arc::new(fake("dependent", &["busy"], &log)),
            Arc::new(broken),
            Arc::new(fake("child", &["broken"], &log)),
        ]
    };
    let plugins = open(dir.path(), build(&busy)).unwrap();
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
    assert_eq!(states(&open(dir.path(), build(&busy)).unwrap()), expected);

    plugins.disable("broken", false).await.unwrap();
    assert_eq!(states(&plugins)[2].1, PluginState::Disabled);
}

#[test]
fn a_plugin_list_that_cannot_be_read_fails_the_start_and_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("plugins.json")).unwrap();

    let opened = open(dir.path(), Vec::new());

    assert!(matches!(opened, Err(PluginError::Load(_))));
    assert!(dir.path().join("plugins.json").is_dir());
}
