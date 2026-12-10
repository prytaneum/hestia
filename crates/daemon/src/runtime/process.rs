//! What entries run, over the supervisor.

use std::sync::Arc;

use engine::{
    Engine, ExitObserver, ProcessIo, ProcessSupervisor, ServerRecord, StartError, StartObserver,
};
use host::Plugins;
use proto::entry::{ProcessInfo, ProcessSpec, ProcessState};
use proto::error::{EntryKind, ErrorInfo};
use proto::wire::{
    instance_id_of_session, instance_session_prefix, server_process_id, SERVER_PROCESS_PREFIX,
};

use super::{EventHub, Runtime};

/// Tells plugins and the instance records when an entry's process starts and
/// exits.
pub(super) fn observe(engine: &Arc<Engine>, plugins: &Arc<Plugins>, hub: Arc<EventHub>) {
    let session_engine = engine.clone();
    let session_plugins = plugins.clone();
    let on_exit: ExitObserver = Arc::new(move |info: &ProcessInfo| {
        if let Some(server) = info.id.strip_prefix(SERVER_PROCESS_PREFIX) {
            let success = info.state == ProcessState::Exited && info.exit_code == Some(0);
            session_plugins.server_stopped(server, success, info.exit_code);
            return;
        }
        let Some(instance_id) = instance_id_of_session(&info.id) else {
            return;
        };
        let elapsed = common::now_unix() - info.started_unix;
        if let Err(e) = session_engine
            .instances()
            .add_playtime(&instance_id, elapsed)
        {
            tracing::warn!(instance = %instance_id, error = %e, "failed to record playtime");
        }
        session_engine.record_plays(&instance_id);
        session_engine.finish_instance_sync(&info.id);
        session_plugins.instance_exited(&instance_id, &info.id, elapsed);
    });
    let start_plugins = plugins.clone();
    let on_start: StartObserver = Arc::new(move |info: &ProcessInfo| {
        if let Some(server) = info.id.strip_prefix(SERVER_PROCESS_PREFIX) {
            start_plugins.server_started(server);
        }
    });
    let processes = engine.processes();
    processes.attach(hub, Some(on_start), Some(on_exit));
    match std::env::current_exe() {
        Ok(exe) => processes.set_relay_program(exe),
        Err(e) => tracing::warn!("cannot locate the daemon binary for the stdin relay: {e}"),
    }
}

/// The JVM arguments plugins add to a Java server's start, or their veto.
pub async fn jvm_hooked(
    engine: &Engine,
    plugins: &Plugins,
    id: &str,
    chain: &host::Chain,
) -> Result<Vec<String>, ErrorInfo> {
    let Some(record) = engine.servers().get(id) else {
        return Ok(Vec::new());
    };
    if record.profile.runtime.java_major().is_none() {
        return Ok(Vec::new());
    }
    let hook = plugins.before_server_start(&record.id, chain).await;
    match hook.vetoed {
        Some(veto) => {
            tracing::info!(server = %record.id, plugin = %veto.plugin, "start vetoed by a plugin");
            Err(ErrorInfo::HookVetoed {
                plugin: veto.plugin,
                hook: "before-server-start".into(),
                reason: veto.reason,
            })
        }
        None => Ok(hook.jvm),
    }
}

pub async fn launch_server(
    engine: &Engine,
    processes: &ProcessSupervisor,
    id: &str,
    hooked: &[String],
) -> Result<ProcessInfo, ErrorInfo> {
    let (record, plan) = engine
        .server_launch_plan(id, hooked)
        .await
        .map_err(engine::error_info)?;
    let ProcessIo { log, stdin, stop } = engine::process_io(record.edition, &plan.cwd);
    let spec = ProcessSpec {
        id: server_process_id(id),
        program: plan.program.to_string_lossy().into_owned(),
        args: plan.args,
        log,
        cwd: Some(plan.cwd),
        env: plan.env.into_iter().collect(),
        stdin,
        stop,
        ..ProcessSpec::default()
    };
    processes
        .start_entry(EntryKind::Server, spec)
        .await
        .map_err(|e| start_error("server", e))
}

pub fn start_error(what: &str, error: StartError) -> ErrorInfo {
    match error {
        StartError::EmptyProgram
        | StartError::InvalidId(_)
        | StartError::ReservedId(_)
        | StartError::HeldWithStdin => ErrorInfo::Internal {
            detail: "invalid launch plan".into(),
        },
        StartError::Spawn { .. } => ErrorInfo::Internal {
            detail: format!("cannot spawn the {what}: {error}"),
        },
    }
}

/// Stop a server and wait for its process to exit. A stop that outlasts the
/// supervisor's wait is an error: the caller abandons its work rather than
/// reuse a tree the server may still hold.
pub async fn stop_server(
    processes: &ProcessSupervisor,
    record: &ServerRecord,
) -> Result<(), ErrorInfo> {
    match processes
        .stop_and_wait(&[server_process_id(&record.id)])
        .await
    {
        true => Ok(()),
        false => Err(ErrorInfo::StopTimedOut {
            name: record.name.clone(),
        }),
    }
}

impl Runtime {
    pub async fn start_server(
        &self,
        id: &str,
        chain: &host::Chain,
    ) -> Result<ProcessInfo, ErrorInfo> {
        let hooked = jvm_hooked(&self.engine, &self.plugins, id, chain).await?;
        launch_server(&self.engine, &self.processes, id, &hooked).await
    }

    /// A veto leaves the server running.
    pub async fn restart_server(
        &self,
        record: &ServerRecord,
        chain: &host::Chain,
    ) -> Result<ProcessInfo, ErrorInfo> {
        let _admission = self
            .plugins
            .admit(<proto::server::ServerRestart as proto::Contract>::OWNERS)?;
        let hooked = jvm_hooked(&self.engine, &self.plugins, &record.id, chain).await?;
        stop_server(&self.processes, record).await?;
        launch_server(&self.engine, &self.processes, &record.id, &hooked).await
    }

    /// Every live session of an instance, newest first.
    pub fn instance_sessions(&self, id: &str) -> Vec<ProcessInfo> {
        let prefix = instance_session_prefix(id);
        let mut sessions: Vec<_> = self
            .processes
            .list()
            .into_iter()
            .filter(|p| p.id.starts_with(&prefix))
            .collect();
        sessions.sort_by_key(|s| std::cmp::Reverse(s.started_unix));
        sessions
    }

    pub fn process_running(&self, id: &str) -> bool {
        self.processes
            .status(id)
            .is_some_and(|info| info.state == ProcessState::Running)
    }

    pub fn instance_running(&self, id: &str) -> bool {
        self.instance_sessions(id)
            .iter()
            .any(|p| p.state == ProcessState::Running)
    }

    /// Returns how many sessions were signalled.
    pub fn stop_instance_sessions(&self, id: &str) -> usize {
        self.instance_sessions(id)
            .into_iter()
            .filter(|p| self.processes.stop(&p.id))
            .count()
    }

    pub fn discard_instance_sessions(&self, id: &str) {
        for session in self.instance_sessions(id) {
            self.processes.discard(&session.id);
        }
    }
}
