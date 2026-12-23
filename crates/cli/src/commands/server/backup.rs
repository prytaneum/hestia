use std::path::PathBuf;

use api::backups::{
    Backup, BackupKind, BackupState, CreateBackup, CreateFromBackup, DownloadBackup, GetBackup,
    ListBackups, ListOrphanedBackups, NewServerName, RemoveBackup, RestoreBackup,
};
use clap::Subcommand;
use client::{Client, ClientError};

use super::game_port;
use super::transfer::download;
use crate::app::App;
use crate::ui::{Confirm, Table, bytes, date};

#[derive(Debug, Subcommand)]
pub enum BackupCommand {
    #[command(
        visible_alias = "list",
        about = "List a server's backups, or those of removed servers"
    )]
    Ls {
        #[arg(help = "Server name or id [default: the servers that were removed]")]
        server: Option<String>,
    },
    #[command(about = "Back up a server, running or stopped, and print the backup's id")]
    Create {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(visible_alias = "inspect", about = "Show a backup")]
    Show {
        #[arg(help = "Backup id")]
        backup: String,
    },
    #[command(about = "Put a server back to a backup, after backing up its current state")]
    Restore {
        #[arg(help = "Backup id")]
        backup: String,
        #[command(flatten)]
        confirm: Confirm,
    },
    #[command(about = "Create a new server from a backup")]
    New {
        #[arg(help = "Backup id")]
        backup: String,
        #[arg(help = "Name of the new server")]
        name: String,
    },
    #[command(about = "Download a backup as a .zip")]
    Get {
        #[arg(help = "Backup id")]
        backup: String,
        #[arg(help = "Where to save it [default: the current folder]")]
        target: Option<PathBuf>,
    },
    #[command(visible_alias = "remove", about = "Remove a backup")]
    Rm {
        #[arg(help = "Backup id")]
        backup: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl BackupCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        match self {
            Self::Ls { server } => list(app, &client, server).await,
            Self::Create { server } => {
                let backup = create(app, &client, server).await?;
                app.output.show(&backup, |backup| backup.id)
            }
            Self::Show { backup } => {
                let backup = client.send(&GetBackup { backup }, &()).await?;
                app.output.show(&backup, describe)
            }
            Self::Restore { backup, confirm } => {
                let found = find(&client, &backup).await?;
                confirm.ask(format_args!(
                    "Put {} back to {}? It stops if it is running, and a backup of its current \
                     state is made first.",
                    found.server,
                    date(found.created_at)
                ));
                let progress = app.output.progress();
                progress.stage("Restoring");
                let server = client.send(&RestoreBackup { backup }, &()).await?;
                drop(progress);
                app.output.note(format_args!("Restored {}", server.name));
                Ok(())
            }
            Self::New { backup, name } => {
                let progress = app.output.progress();
                progress.stage("Creating the server");
                let route = CreateFromBackup { backup };
                let server = client.send(&route, &NewServerName { name }).await?;
                drop(progress);
                app.output.show(&server, |server| server.id)?;
                app.output.note(format_args!(
                    "Created server {} on port {}",
                    server.name,
                    game_port(&server)
                ));
                Ok(())
            }
            Self::Get { backup, target } => {
                let target = match target {
                    Some(target) => target,
                    None => {
                        let found = find(&client, &backup).await?;
                        PathBuf::from(
                            found
                                .created_at
                                .format("backup-%Y-%m-%d-%H%M.zip")
                                .to_string(),
                        )
                    }
                };
                download(app, &client, &DownloadBackup { backup }, &target).await
            }
            Self::Rm { backup, confirm } => {
                let found = find(&client, &backup).await?;
                let label = format!(
                    "the backup of {} from {}",
                    found.server,
                    date(found.created_at)
                );
                confirm.ask(format_args!("Remove {label}? This cannot be undone."));
                client.send(&RemoveBackup { backup }, &()).await?;
                app.output.note(format_args!("Removed {label}"));
                Ok(())
            }
        }
    }
}

pub(super) async fn create(
    app: &App,
    client: &Client,
    server: String,
) -> Result<Backup, ClientError> {
    let progress = app.output.progress();
    progress.stage("Backing up");
    let backup = client.send(&CreateBackup { server }, &()).await?;
    drop(progress);
    if !backup.skipped.is_empty() {
        app.output.note(format_args!(
            "These could not be read and are not in the backup:\n  {}",
            backup.skipped.join("\n  ")
        ));
    }
    Ok(backup)
}

async fn find(client: &Client, backup: &str) -> Result<Backup, ClientError> {
    let route = GetBackup {
        backup: backup.to_owned(),
    };
    client.send(&route, &()).await
}

async fn list(app: &App, client: &Client, server: Option<String>) -> Result<(), ClientError> {
    let (backups, empty) = match server {
        Some(server) => (
            client.send(&ListBackups { server }, &()).await?.backups,
            "No backups yet, make one with `hestia server backup create`",
        ),
        None => (
            client.send(&ListOrphanedBackups {}, &()).await?,
            "No removed server left backups, name a server to list its own",
        ),
    };
    app.output.show(&backups, |backups| {
        Table::new(
            [
                "ID",
                "SERVER",
                "MADE",
                "KIND",
                "SIZE",
                "SOFTWARE",
                "MINECRAFT",
            ],
            backups.iter().map(|backup| {
                [
                    backup.id.to_string(),
                    backup.server.clone(),
                    date(backup.created_at),
                    kind(backup.kind).to_owned(),
                    state(&backup.state),
                    software(backup),
                    backup.game_version.clone(),
                ]
            }),
        )
    })?;
    if backups.is_empty() {
        app.output.note(empty);
    }
    Ok(())
}

fn describe(backup: &Backup) -> String {
    let mut lines = vec![
        format!("Id:        {}", backup.id),
        format!("Server:    {}", backup.server),
        format!("Made:      {}", date(backup.created_at)),
        format!("Kind:      {}", kind(backup.kind)),
        format!("Size:      {}", state(&backup.state)),
        format!("Software:  {}", software(backup)),
        format!("Minecraft: {}", backup.game_version),
        format!("Worlds:    {}", bytes(backup.contents.worlds)),
        format!("Content:   {}", bytes(backup.contents.content)),
        format!("Other:     {}", bytes(backup.contents.other)),
    ];
    if let BackupState::Failed { error } = &backup.state {
        lines.push(format!("Error:     {}", error.detail));
    }
    if !backup.skipped.is_empty() {
        lines.push("Left out, they could not be read:".to_owned());
        lines.extend(backup.skipped.iter().map(|path| format!("  {path}")));
    }
    lines.join("\n")
}

fn software(backup: &Backup) -> String {
    match &backup.software_version {
        Some(version) => format!("{} {version}", backup.software),
        None => backup.software.clone(),
    }
}

fn state(state: &BackupState) -> String {
    match state {
        BackupState::Running => "running".to_owned(),
        BackupState::Finished { size } => bytes(*size),
        BackupState::Failed { .. } => "failed".to_owned(),
    }
}

fn kind(kind: BackupKind) -> &'static str {
    match kind {
        BackupKind::Manual => "manual",
        BackupKind::Automatic => "automatic",
        BackupKind::BeforeRestore => "before restore",
    }
}
