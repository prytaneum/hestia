use std::pin::pin;
use std::sync::Arc;

use host::{Invocation, JobOutcome, Plugins};
use proto::error::ErrorInfo;
use proto::plugin::{PluginRun, PluginRunDone};

use super::job::{Admitted, Spec};
use crate::runtime::{Runtime, Surface};

pub struct PluginCommand {
    /// Empty generates one naming the plugin.
    pub id: String,
    pub plugin: String,
    pub command: String,
    pub args: String,
    /// Otherwise the plugin started it itself through `jobs.start`, and only it
    /// hears when its own job ends.
    pub person: bool,
    pub locale: Option<String>,
}

impl Runtime {
    /// Checked before the job starts, so a refusal answers the caller instead
    /// of failing a job.
    pub fn start_plugin_command(
        &self,
        jobs: &Admitted<'_>,
        command: PluginCommand,
    ) -> Result<String, ErrorInfo> {
        self.plugins()
            .check_command(&command.plugin, &command.command, &command.args)?;
        Ok(jobs.start_plugin_command(self.plugins().clone(), self.surface().clone(), command))
    }
}

impl Admitted<'_> {
    /// A cancel is cooperative first: the plugin sees it through
    /// `progress.cancelled`, and one that has not stopped when its grace runs
    /// out is dropped. The job then reports `cancelled`; whatever the plugin
    /// wrote to `/data` stays, and the locks it held are released.
    fn start_plugin_command(
        &self,
        plugins: Arc<Plugins>,
        surface: Arc<Surface>,
        command: PluginCommand,
    ) -> String {
        let id = match command.id.is_empty() {
            true => client::job_id(&format!("plugin-{}", command.plugin)),
            false => command.id.clone(),
        };
        let spec = Spec {
            id: id.clone(),
            prefix: "plugin",
            claim: None,
            subject: None,
        };
        let PluginCommand {
            plugin,
            command,
            args,
            person,
            locale,
            ..
        } = command;

        self.run::<PluginRun, _>(spec, move |_engine, reporter| {
            Box::pin(async move {
                let mut reports = surface.watch_progress(&id);
                let invocation = Invocation {
                    person,
                    job: Some(id.clone()),
                    cancelled: reporter.cancel().flag(),
                    locale,
                };
                let report = reporter.checked();
                let result = {
                    let mut called =
                        pin!(plugins.run_command(&plugin, &command, &args, invocation));
                    loop {
                        tokio::select! {
                            result = &mut called => break result,
                            Some(update) = reports.changed() => { let _ = report(&update); }
                        }
                    }
                };
                if let Some(update) = reports.unseen() {
                    let _ = report(&update);
                }

                let cancelled = reporter.cancel().is_cancelled();
                let outcome = match (&result, cancelled) {
                    (Ok(()), _) => JobOutcome::Succeeded,
                    (Err(_), true) => JobOutcome::Cancelled,
                    (Err(error), false) => JobOutcome::Failed(error.to_string()),
                };
                if !person {
                    tokio::spawn(async move { plugins.job_done(&plugin, &id, &outcome).await });
                }
                match result {
                    Ok(()) => Ok(PluginRunDone {}),
                    Err(_) if cancelled => Err(engine::Cancelled.into()),
                    Err(error) => Err(anyhow::Error::new(ErrorInfo::from(error))),
                }
            })
        })
    }
}
