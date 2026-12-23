use api::backups::{
    Backup, BackupContents, BackupKind, BackupState, Backups, CreateBackup, CreateFromBackup,
    DownloadBackup, GetBackup, ListBackups, ListOrphanedBackups, NewServerName, RemoveBackup,
    RestoreBackup,
};
use api::servers::Server;
use minecraft::server as domain;

use super::server::wire as wire_server;
use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, DownloadBody, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, create)
        .add(Access::Paired, orphaned)
        .add(Access::Paired, get)
        .add(Access::Paired, remove)
        .add(Access::Paired, restore)
        .add(Access::Paired, create_server)
        .download(Access::Paired, download);
}

async fn list(ctx: Ctx, ListBackups { server }: ListBackups, (): ()) -> Result<Backups, ApiError> {
    let servers = ctx.state.servers();
    let backups = servers.backups(&server).await?;
    Ok(Backups {
        backups: backups.into_iter().map(wire).collect(),
        available: servers.backup_space().await,
    })
}

async fn create(
    ctx: Ctx,
    CreateBackup { server }: CreateBackup,
    (): (),
) -> Result<Backup, ApiError> {
    Ok(wire(ctx.state.servers().back_up(&server).await?))
}

async fn orphaned(ctx: Ctx, _: ListOrphanedBackups, (): ()) -> Result<Vec<Backup>, ApiError> {
    let backups = ctx.state.servers().orphaned_backups().await?;
    Ok(backups.into_iter().map(wire).collect())
}

async fn get(ctx: Ctx, GetBackup { backup }: GetBackup, (): ()) -> Result<Backup, ApiError> {
    Ok(wire(ctx.state.servers().backup(&backup).await?))
}

async fn remove(ctx: Ctx, RemoveBackup { backup }: RemoveBackup, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove_backup(&backup).await?)
}

async fn restore(
    ctx: Ctx,
    RestoreBackup { backup }: RestoreBackup,
    (): (),
) -> Result<Server, ApiError> {
    let server = ctx.state.servers().restore_backup(&backup).await?;
    Ok(wire_server(server))
}

async fn create_server(
    ctx: Ctx,
    CreateFromBackup { backup }: CreateFromBackup,
    NewServerName { name }: NewServerName,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    Ok(wire_server(
        servers.create_from_backup(&backup, &name).await?,
    ))
}

async fn download(
    ctx: Ctx,
    DownloadBackup { backup }: DownloadBackup,
) -> Result<DownloadBody, ApiError> {
    Ok(ctx.state.servers().open_backup(&backup).await?)
}

fn wire(backup: domain::Backup) -> Backup {
    let server = backup.server.0;
    Backup {
        id: backup.id,
        kind: match backup.kind {
            domain::BackupKind::Manual => BackupKind::Manual,
            domain::BackupKind::Automatic => BackupKind::Automatic,
            domain::BackupKind::BeforeRestore => BackupKind::BeforeRestore,
        },
        state: match (backup.size, backup.error) {
            (_, Some(error)) => BackupState::Failed { error: error.0 },
            (Some(size), None) => BackupState::Finished {
                size: u64::try_from(size).unwrap_or_default(),
            },
            (None, None) => BackupState::Running,
        },
        server: server.name,
        software: server.software,
        software_version: server.software_version,
        game_version: server.game_version,
        contents: BackupContents {
            worlds: backup.contents.worlds,
            content: backup.contents.content,
            other: backup.contents.other,
        },
        skipped: backup.skipped.0,
        created_at: backup.created_at,
    }
}
