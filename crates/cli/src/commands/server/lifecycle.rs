//! Driving a server through the supervisor.

use anyhow::{Context, Result};
use client::proto::error::{EntryKind, EntryTarget};
use client::Client;

use super::entry;
use crate::support::process::{follow_logs, monitor as monitor_process};
use crate::ui::{self, Spinner, View};

fn server_target(server: &str) -> EntryTarget {
    EntryTarget::new(EntryKind::Server, server)
}

pub(super) async fn start(client: &Client, server: &str) -> Result<()> {
    let pid = start_quiet(client, server).await?;
    ui::show(View::line(format!("server '{server}' started (pid {pid})")))
}

/// Start without the stdout line, for the attach path.
pub(super) async fn start_quiet(client: &Client, server: &str) -> Result<u32> {
    let started = {
        let _spinner = Spinner::start(format!("starting '{server}'"));
        client.server().start(server).await?
    };
    ui::show_warnings(&started.warnings)?;
    Ok(started.pid)
}

pub(in crate::commands) async fn stop(client: &Client, server: &str) -> Result<()> {
    {
        let _spinner = Spinner::start(format!("stopping '{server}'"));
        client.entry().stop(&server_target(server), None).await?;
    }
    ui::show(View::line(format!("server '{server}' stopped")))
}

pub(super) async fn restart(client: &Client, server: &str) -> Result<()> {
    let pid = restart_quiet(client, server).await?;
    ui::show(View::line(format!(
        "server '{server}' restarted (pid {pid})"
    )))
}

/// Restart without the stdout line, for the attach path.
pub(super) async fn restart_quiet(client: &Client, server: &str) -> Result<u32> {
    let restarted = {
        let _spinner = Spinner::start(format!("restarting '{server}'"));
        client.server().restart(server).await?
    };
    ui::show_warnings(&restarted.warnings)?;
    Ok(restarted.pid)
}

/// Following is scoped to the **server**, not its current process: a stop leaves
/// the stream open and the next start resumes it.
pub(in crate::commands) async fn logs(
    client: &Client,
    server: &str,
    tail: Option<usize>,
    follow: bool,
) -> Result<()> {
    let lines = client
        .entry()
        .logs(&server_target(server), None, tail)
        .await?;
    if lines.is_empty() && !follow {
        return ui::show(View::note("no output captured (has it been started?)"));
    }
    for line in lines {
        ui::show(View::line(line.line))?;
    }
    if !follow {
        return Ok(());
    }
    let info = client.server().status(server).await?;
    let key = client::proto::wire::server_process_id(&info.id);
    follow_logs(client, "server", &info.name, &key, false).await
}

pub(super) async fn monitor(client: &Client, server: &str) -> Result<()> {
    let info = client.server().status(server).await?;
    let process = entry::running_process(&info)
        .with_context(|| format!("server '{}' is not running", info.name))?;
    let title = format!("{} — resources", info.name);
    monitor_process(client, process.id, title).await
}
