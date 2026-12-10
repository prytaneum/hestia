//! Launching an instance and driving it through the supervisor.

use anyhow::{bail, Context, Result};
use client::proto::entry::ProcessState;
use client::proto::error::{EntryKind, EntryTarget};
use client::proto::instance::{InstanceLaunchDone, QuickPlay, Replace};
use client::Client;

use super::entry;
use crate::support::process::{follow_logs, monitor as monitor_process};
use crate::ui::{self, ProvisionReporter, Spinner, View};

/// Launch, then follow the output until it exits or Ctrl-C (unless detached or
/// piped).
pub(super) async fn launch(client: &Client, options: Launch<'_>) -> Result<()> {
    let reference = options.reference;
    let detach = options.detach;
    let launched = launch_once(client, &options).await?;
    let process_id = launched.process_id;
    ui::show(View::line(format!(
        "instance '{reference}' launched (pid {})",
        launched.pid
    )))?;
    ui::show_warnings(&launched.warnings)?;
    if detach || !ui::interactive_output() {
        return Ok(());
    }
    let backfill = client
        .entry()
        .logs(
            &instance_target(reference),
            Some(process_id.clone()),
            Some(100),
        )
        .await
        .unwrap_or_default();
    for line in backfill {
        ui::show(View::line(line.line))?;
    }
    follow_logs(client, "instance", reference, &process_id, true).await
}

/// One launch's inputs, as named fields so its adjacent bools cannot be swapped.
#[derive(Default)]
pub(super) struct Launch<'a> {
    pub reference: &'a str,
    pub account: &'a str,
    pub new_session: bool,
    pub detach: bool,
    pub quick_play: Option<QuickPlay>,
    pub offline: bool,
    pub replace: Option<Replace>,
}

/// Launch; on an expired sign-in offer to re-auth and retry once.
async fn launch_once(client: &Client, options: &Launch<'_>) -> Result<InstanceLaunchDone> {
    let mut retried = false;
    loop {
        let result = ProvisionReporter::run(None, async |on_progress| {
            client
                .instance()
                .launch(
                    client::LaunchOptions {
                        instance: options.reference,
                        account: options.account,
                        new_session: options.new_session,
                        quick_play: options.quick_play.clone(),
                        offline: options.offline,
                        replace: options.replace.clone(),
                    },
                    on_progress,
                )
                .await
        })
        .await;
        match result {
            Ok(launched) => return Ok(launched),
            Err(e) if is_unauthorized(&e) => {
                if retried || !ui::interactive_output() {
                    bail!(
                        "your Microsoft sign-in has expired; run `hestia account login`, then try again"
                    );
                }
                ui::show(View::note("your Microsoft sign-in has expired"))?;
                if !ui::confirm("Sign in again now?", "sign in", "cancel")? {
                    bail!("sign-in required to play");
                }
                crate::commands::account::login(client).await?;
                retried = true;
            }
            Err(e) => return Err(e.into()),
        }
    }
}

fn is_unauthorized(err: &client::IpcError) -> bool {
    matches!(err, client::IpcError::Daemon { code, .. } if code == client::errors::UNAUTHORIZED)
}

pub(in crate::commands) async fn stop(
    client: &Client,
    instance: &str,
    session: Option<String>,
) -> Result<()> {
    let target = resolve_session(client, instance, &session).await?;
    {
        let _spinner = Spinner::start(format!("stopping '{instance}'"));
        client
            .entry()
            .stop(&instance_target(instance), target.clone())
            .await?;
    }
    match target {
        Some(id) => ui::show(View::line(format!(
            "instance '{instance}' session {} stopped",
            entry::session_handle(&id)
        ))),
        None => ui::show(View::line(format!("instance '{instance}' stopped"))),
    }
}

pub(in crate::commands) async fn restart(
    client: &Client,
    instance: &str,
    session: Option<String>,
    account: &str,
    detach: bool,
) -> Result<()> {
    let replace = match resolve_session(client, instance, &session).await? {
        Some(id) => Replace::One(id),
        None => Replace::All,
    };
    launch(
        client,
        Launch {
            reference: instance,
            account,
            detach,
            replace: Some(replace),
            ..Launch::default()
        },
    )
    .await
}

/// `None` stays `None` (all sessions / newest).
async fn resolve_session(
    client: &Client,
    instance: &str,
    session: &Option<String>,
) -> Result<Option<String>> {
    match session {
        Some(input) => {
            let info = entry::fetch(client, instance).await?;
            Ok(Some(entry::resolve_session(&info, input)?))
        }
        None => Ok(None),
    }
}

fn instance_target(instance: &str) -> EntryTarget {
    EntryTarget::new(EntryKind::Instance, instance)
}

/// A named `--session` is one process and its exit ends the follow; without one
/// the stream survives a session ending and picks up the next launch.
pub(in crate::commands) async fn logs(
    client: &Client,
    instance: &str,
    session: Option<String>,
    tail: Option<usize>,
    follow: bool,
) -> Result<()> {
    let target = resolve_session(client, instance, &session).await?;
    let lines = client
        .entry()
        .logs(&instance_target(instance), target.clone(), tail)
        .await?;
    if lines.is_empty() && !follow {
        return ui::show(View::note("no output captured (has it been launched?)"));
    }
    for line in lines {
        ui::show(View::line(line.line))?;
    }
    if !follow {
        return Ok(());
    }
    let info = entry::fetch(client, instance).await?;
    let key = target
        .clone()
        .unwrap_or_else(|| client::proto::wire::instance_process_id(&info.id));
    follow_logs(client, "instance", &info.name, &key, target.is_some()).await
}

/// Monitor the named session, else the newest running one.
pub(super) async fn monitor(
    client: &Client,
    instance: &str,
    session: Option<String>,
) -> Result<()> {
    let target = resolve_session(client, instance, &session).await?;
    let info = entry::fetch(client, instance).await?;
    let process_id = match target {
        Some(id) => id,
        None => info
            .sessions
            .iter()
            .find(|p| p.state == ProcessState::Running)
            .map(|p| p.id.clone())
            .with_context(|| format!("instance '{}' is not running", info.name))?,
    };
    let title = format!("{} — resources", info.name);
    monitor_process(client, process_id, title).await
}
