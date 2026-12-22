use std::collections::BTreeMap;

use api::servers::{
    CreateServer, GameVersion, GetProperties, InstallServer, KillServer, ListServers, ListSoftware,
    ListSoftwareGameVersions, ListSoftwareVersions, NewServer, Property, RemoveServer,
    RestartServer, Server, ServerUpdate, Software, SoftwareVersion, StartServer, StopServer,
    UpdateProperties, UpdateServer,
};
use api::system::{DiskUsage, GetDiskUsage};
use common::error::ErrorPayload;
use common::pagination::Page;
use storage::Layout;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use crate::command::CommandResult;
use crate::daemon::Remotes;
use crate::storage::Storage;

const PAGE_SIZE: u32 = 100;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn software(remotes: State<'_, Remotes>, remote: String) -> CommandResult<Vec<Software>> {
    Ok(remotes.send(&remote, &ListSoftware {}, &()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn software_game_versions(
    remotes: State<'_, Remotes>,
    remote: String,
    software: String,
) -> CommandResult<Vec<GameVersion>> {
    let route = ListSoftwareGameVersions { software };
    Ok(remotes.send(&remote, &route, &()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn software_versions(
    remotes: State<'_, Remotes>,
    remote: String,
    software: String,
    game_version: String,
) -> CommandResult<Vec<SoftwareVersion>> {
    let route = ListSoftwareVersions {
        software,
        game_version,
    };
    Ok(remotes.send(&remote, &route, &()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "debug", Debug))]
pub async fn servers(remotes: State<'_, Remotes>, remote: String) -> CommandResult<Vec<Server>> {
    let mut servers = Vec::new();
    for page in 1.. {
        let route = ListServers(Page {
            page,
            page_size: PAGE_SIZE,
        });
        let found = remotes.send(&remote, &route, &()).await?;
        servers.extend(found.data);
        if u64::from(page) >= found.pagination.total_pages {
            break;
        }
    }
    Ok(servers)
}

#[tauri::command]
#[tracing::instrument(skip(remotes, server), err(level = "warn", Debug))]
pub async fn create_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: NewServer,
) -> CommandResult<Server> {
    let server = remotes.send(&remote, &CreateServer {}, &server).await?;
    let route = InstallServer {
        server: server.id.to_string(),
    };
    if let Err(error) = remotes.send(&remote, &route, &()).await {
        tracing::warn!(id = %server.id, %error, "failed to install the new server");
    }
    Ok(server)
}

#[tauri::command]
#[tracing::instrument(skip(remotes, update), err(level = "warn", Debug))]
pub async fn update_server_settings(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    update: ServerUpdate,
) -> CommandResult<Server> {
    Ok(remotes
        .send(&remote, &UpdateServer { server }, &update)
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn delete_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<()> {
    Ok(remotes.send(&remote, &RemoveServer { server }, &()).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn install_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<Server> {
    Ok(remotes
        .send(&remote, &InstallServer { server }, &())
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn start_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<Server> {
    Ok(remotes.send(&remote, &StartServer { server }, &()).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn stop_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<Server> {
    Ok(remotes.send(&remote, &StopServer { server }, &()).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn restart_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<Server> {
    Ok(remotes
        .send(&remote, &RestartServer { server }, &())
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn kill_server(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<Server> {
    Ok(remotes.send(&remote, &KillServer { server }, &()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn server_properties(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
) -> CommandResult<Vec<Property>> {
    Ok(remotes
        .send(&remote, &GetProperties { server }, &())
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes, changes), err(level = "warn", Debug))]
pub async fn set_server_properties(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    changes: BTreeMap<String, Option<String>>,
) -> CommandResult<Vec<Property>> {
    Ok(remotes
        .send(&remote, &UpdateProperties { server }, &changes)
        .await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn disk_usage(remotes: State<'_, Remotes>, remote: String) -> CommandResult<DiskUsage> {
    Ok(remotes.send(&remote, &GetDiskUsage {}, &()).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, storage), err(level = "warn", Debug))]
pub async fn open_server_folder(
    app: AppHandle,
    storage: State<'_, Storage>,
    server: Uuid,
) -> CommandResult<()> {
    let dir = Layout::new(storage.home())
        .servers()
        .join(server.to_string());
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(ErrorPayload::internal)
}
