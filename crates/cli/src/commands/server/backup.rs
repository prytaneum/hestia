//! `hestia server <name> backup …`. Scheduled backups are `server task backup`.

use anyhow::{bail, Context, Result};
use clap::Subcommand;
use client::proto::game::{ProvisionPhase, ProvisionProgress};
use client::proto::server::BackupInfo;
use client::Client;

use super::entry;
use crate::support::cells::{age_cell, age_label};
use crate::ui::{self, Cell, ProvisionReporter, View};

#[derive(Subcommand)]
pub enum BackupCmd {
    /// Archive the server's data (a running server keeps running; its world
    /// saving pauses during the archive)
    Create,
    /// Stored backups, newest first
    #[command(visible_alias = "ls")]
    List,
    /// Replace a stopped server's data with a backup's content (the current
    /// jar and libraries are kept)
    Restore {
        /// Backup id (prompts when omitted)
        backup: Option<String>,
        #[arg(long, help = "Replace the current data without confirming")]
        force: bool,
    },
    /// Delete a backup
    #[command(visible_alias = "rm")]
    Remove {
        /// Backup id (prompts when omitted)
        backup: Option<String>,
    },
}

pub(super) async fn run(client: &Client, server: &str, cmd: BackupCmd) -> Result<()> {
    let info = entry::require(client, server).await?;
    match cmd {
        BackupCmd::Create => {
            let first = starting_at(ProvisionPhase::Backup);
            let backup = ProvisionReporter::run(first, async |on_progress| {
                client.server().backup_create(&info.id, on_progress).await
            })
            .await?;
            ui::show(View::line(format!(
                "backup '{}' of '{}' created ({})",
                backup.id,
                info.name,
                ui::human_bytes(backup.size)
            )))
        }
        BackupCmd::List => {
            let backups = client.server().backup_list(&info.id).await?;
            if backups.is_empty() {
                return ui::show(View::empty(format!(
                    "no backups yet (hestia server {server} backup create)"
                )));
            }
            show_backups(format!("{} backups", info.name), backups)
        }
        BackupCmd::Restore { backup, force } => {
            let backups = client.server().backup_list(&info.id).await?;
            let backup = pick_backup(backups, backup)?;
            if !force {
                confirm_restore(&info.name, &backup)?;
            }
            let first = starting_at(ProvisionPhase::Extract);
            ProvisionReporter::run(first, async |on_progress| {
                client
                    .server()
                    .backup_restore(&info.id, &backup.id, on_progress)
                    .await
            })
            .await?;
            ui::show(View::line(format!(
                "backup '{}' restored onto '{}'",
                backup.id, info.name
            )))
        }
        BackupCmd::Remove { backup } => {
            let backups = client.server().backup_list(&info.id).await?;
            let backup = pick_backup(backups, backup)?;
            client.server().backup_remove(&info.id, &backup.id).await?;
            ui::show(View::line(format!("backup '{}' removed", backup.id)))
        }
    }
}

/// What the gauge reads before the daemon's first event.
fn starting_at(phase: ProvisionPhase) -> Option<ProvisionProgress> {
    Some(ProvisionProgress {
        phase,
        ..Default::default()
    })
}

fn show_backups(title: String, backups: Vec<BackupInfo>) -> Result<()> {
    let rows = backups
        .iter()
        .map(|b| {
            vec![
                b.id.clone().into(),
                Cell::token(b.kind.as_str(), &b.kind),
                Cell::bytes(b.size),
                age_cell(b.created_unix),
            ]
        })
        .collect();
    ui::show(
        View::table(title, ["ID", "KIND", "SIZE", "AGE"], rows)
            .keyed(["id", "kind", "size", "created"]),
    )
}

/// The backup `provided` names, otherwise one picked from a selector.
fn pick_backup(backups: Vec<BackupInfo>, provided: Option<String>) -> Result<BackupInfo> {
    if backups.is_empty() {
        bail!("no backups yet (see `backup create`)");
    }
    if let Some(reference) = provided {
        return backups
            .into_iter()
            .find(|b| b.id == reference)
            .with_context(|| format!("no backup matches '{reference}'"));
    }
    let labels: Vec<String> = backups
        .iter()
        .map(|b| {
            format!(
                "{} ({}, {}, {})",
                b.id,
                b.kind.as_str(),
                ui::human_bytes(b.size),
                age_label(b.created_unix)
            )
        })
        .collect();
    let index = ui::select("select a backup", &labels)?;
    Ok(backups.into_iter().nth(index).expect("selector index"))
}

/// Interactive fallback for a missing `--force`; errors when stdin is not a
/// terminal so scripts must pass the flag explicitly.
fn confirm_restore(name: &str, backup: &BackupInfo) -> Result<()> {
    let restore = ui::confirm(
        &format!(
            "restoring '{}' replaces the current world and settings of '{name}'",
            backup.id
        ),
        "restore",
        "cancel",
    )
    .context("pass --force to restore without confirming")?;
    if !restore {
        bail!("restore cancelled");
    }
    Ok(())
}
