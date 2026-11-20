//! Answers the registry's question "does this plugin have work you cannot
//! count" from the supervisor's live processes. They outlive the daemon, so the
//! registry's own counter cannot see them.

use std::sync::Arc;

use engine::ProcessSupervisor;
use kernel::HostWork;
use proto::error::EntryKind;
use proto::naming::{INSTANCES_PLUGIN, SERVERS_PLUGIN};

pub fn processes(supervisor: Arc<ProcessSupervisor>) -> HostWork {
    Arc::new(move |plugin: &str| match plugin {
        SERVERS_PLUGIN => supervisor.running_of(EntryKind::Server),
        INSTANCES_PLUGIN => supervisor.running_of(EntryKind::Instance),
        _ => false,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use kernel::{Builtin, Descriptor};

    /// A built-in that owns nothing but its id, for tests of what counts as its work.
    pub(crate) struct Owner(pub &'static str);

    impl Builtin for Owner {
        fn descriptor(&self) -> Descriptor {
            Descriptor {
                id: self.0,
                name: "Owner",
                provides: None,
                requires: &[],
            }
        }

        fn enable(&self) -> anyhow::Result<()> {
            Ok(())
        }

        fn disable(&self) {}
    }

    pub(crate) fn registry(dir: &std::path::Path, ids: &[&'static str]) -> kernel::Plugins {
        let owners = ids
            .iter()
            .map(|id| Arc::new(Owner(id)) as Arc<dyn Builtin>)
            .collect();
        kernel::Plugins::new(dir, owners, None).expect("registry")
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_live_entry_process_keeps_its_kinds_plugin_from_being_disabled() {
        use kernel::PluginError;
        use proto::error::EntryKind;
        use proto::naming::{INSTANCES_PLUGIN, SERVERS_PLUGIN};
        use proto::process::ProcessSpec;

        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let processes = engine.processes().clone();
        let plugins = registry(home.path(), &[SERVERS_PLUGIN, INSTANCES_PLUGIN])
            .with_host_work(super::processes(processes.clone()));
        processes
            .start_entry(
                EntryKind::Server,
                ProcessSpec {
                    id: "server-a".into(),
                    program: "/bin/sh".into(),
                    args: vec!["-c".into(), "sleep 300".into()],
                    ..Default::default()
                },
            )
            .await
            .unwrap();

        assert!(matches!(
            plugins.disable(SERVERS_PLUGIN, false).await,
            Err(PluginError::Busy(id)) if id == SERVERS_PLUGIN
        ));
        plugins.disable(INSTANCES_PLUGIN, false).await.unwrap();

        processes.stop_all_and_wait().await;
        plugins.disable(SERVERS_PLUGIN, false).await.unwrap();
    }
}
