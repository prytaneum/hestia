//! What the daemon does on a clock, checked once a minute: each running
//! server's scheduled tasks — a restart, a console command, a backup. A stopped
//! server's world cannot change, so nothing is scheduled against it; the
//! pre-update and on-demand backups cover it.

use std::sync::Arc;
use std::time::Duration;

use proto::backup::ServerBackupCreate;
use proto::server::{ServerCommand, ServerRestart};
use proto::tasks::TaskAction;
use proto::Contract;

use super::{server_process_id, BackupJob, JobKind, Runtime};

const TICK: Duration = Duration::from_secs(60);

/// Scheduled archives a backup task keeps when it names no retention.
const DEFAULT_RETENTION: usize = 7;

pub fn spawn_task_scheduler(runtime: Arc<Runtime>) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tick.tick().await;
            run_due_tasks(&runtime).await;
        }
    });
}

fn owners(action: TaskAction) -> &'static [&'static str] {
    match action {
        TaskAction::Command => ServerCommand::OWNERS,
        TaskAction::Restart => ServerRestart::OWNERS,
        TaskAction::Backup => ServerBackupCreate::OWNERS,
    }
}

/// Run each running server's scheduled tasks that have come due. A task is
/// stamped before it runs, so one that fails waits for its next slot instead
/// of retrying every tick.
async fn run_due_tasks(runtime: &Runtime) {
    let engine = runtime.engine();
    let now = common::now_unix();
    let midnight = common::local_midnight_unix();
    for record in engine.servers().list() {
        let process_id = server_process_id(&record.id);
        if !record.ready() {
            continue;
        }
        for task in record.tasks.iter().filter(|task| task.enabled) {
            let due = engine::Schedule::parse(&task.schedule)
                .is_ok_and(|schedule| schedule.due(task.last_run_unix, now, midnight));
            if !due || !runtime.process_running(&process_id) {
                continue;
            }
            if let Some(plugin) = &task.saved_by {
                if !runtime
                    .plugins()
                    .may_run_task(plugin, &record.id, task.action)
                {
                    tracing::info!(server = %record.id, task = %task.id, %plugin, "scheduled task skipped: its plugin may no longer run it");
                    continue;
                }
            }
            let admission = match runtime.plugins().admit(owners(task.action)) {
                Ok(admission) => admission,
                Err(refusal) => {
                    tracing::info!(server = %record.id, task = %task.id, %refusal, "scheduled task skipped");
                    continue;
                }
            };
            // A backup or a version change owns the tree; a task under it would
            // corrupt one or the other, so it waits for a later tick.
            let kind = match task.action {
                TaskAction::Backup => JobKind::Backup,
                TaskAction::Restart | TaskAction::Command => JobKind::Launch,
            };
            let Ok(claim) = runtime.claims().claim(process_id.clone(), kind) else {
                continue;
            };
            if let Err(e) = engine.servers().mark_task_run(&record.id, &task.id, now) {
                tracing::warn!(server = %record.id, task = %task.id, error = format!("{e:#}"), "cannot stamp a task; skipping it");
                continue;
            }
            tracing::info!(server = %record.id, task = %task.id, action = ?task.action, "scheduled task starting");
            let outcome = match task.action {
                TaskAction::Command => engine
                    .server_command(&record.id, &task.command)
                    .await
                    .map(|_| ())
                    .map_err(|e| format!("{e:#}")),
                TaskAction::Restart => runtime
                    .restart_server(&record, &kernel::Chain::default())
                    .await
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
                TaskAction::Backup => {
                    let job = BackupJob::ServerBackup {
                        server_id: record.id.clone(),
                        live: true,
                        scheduled_retention: Some(
                            task.retention.map_or(DEFAULT_RETENTION, |n| n as usize),
                        ),
                    };
                    runtime
                        .jobs()
                        .admitted(admission)
                        .start_backup::<ServerBackupCreate>(job, String::new(), claim);
                    Ok(())
                }
            };
            if let Err(error) = outcome {
                tracing::warn!(server = %record.id, task = %task.id, error, "scheduled task failed");
            }
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::sync::Arc;

    use proto::error::EntryKind;
    use proto::process::{LogSource, ProcessSpec};
    use proto::profile::ServerProfile;
    use proto::tasks::{ServerTask, TaskAction};

    use super::*;

    async fn run_with_servers(
        enabled: bool,
        action: TaskAction,
        saved_by: Option<&str>,
    ) -> (i64, bool) {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let record = engine
            .servers()
            .create("smp", Default::default(), ServerProfile::default(), None)
            .unwrap();
        engine.servers().mark_ready(&record.id).unwrap();
        engine
            .servers()
            .save_task(
                &record.id,
                ServerTask {
                    action,
                    command: "list".into(),
                    schedule: "5m".into(),
                    enabled: true,
                    saved_by: saved_by.map(str::to_owned),
                    ..ServerTask::default()
                },
                1,
            )
            .unwrap();
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        if !enabled {
            runtime.plugins().disable(SERVERS, false).await.unwrap();
        }
        let process_id = server_process_id(&record.id);
        runtime
            .processes()
            .start_entry(
                EntryKind::Server,
                ProcessSpec {
                    id: process_id.clone(),
                    program: "/bin/sh".into(),
                    args: vec!["-c".into(), "sleep 300".into()],
                    log: LogSource::Capture,
                    ..ProcessSpec::default()
                },
            )
            .await
            .unwrap();

        run_due_tasks(&runtime).await;

        let stamped = runtime.engine().servers().get(&record.id).unwrap().tasks[0].last_run_unix;
        let claimable = runtime
            .claims()
            .claim(process_id.clone(), JobKind::Launch)
            .is_ok();
        runtime.processes().stop(&process_id);
        (stamped, claimable)
    }

    const SERVERS: &str = proto::naming::SERVERS_PLUGIN;

    #[tokio::test]
    async fn a_due_task_of_a_server_is_skipped_while_servers_is_off() {
        let (stamped, claimable) = run_with_servers(false, TaskAction::Restart, None).await;
        assert_eq!(stamped, 1, "a skipped task is not stamped");
        assert!(claimable, "a skipped task takes no claim");

        let (stamped, _) = run_with_servers(true, TaskAction::Command, None).await;
        assert!(stamped > 1, "the same task runs once servers is on");
    }

    #[tokio::test]
    async fn a_due_task_runs_only_while_the_plugin_that_saved_it_may_still_run_it() {
        let (stamped, claimable) = run_with_servers(true, TaskAction::Command, Some("ghost")).await;
        assert_eq!(stamped, 1, "a plugin that is gone leaves its task unrun");
        assert!(claimable, "a skipped task takes no claim");
    }
}
