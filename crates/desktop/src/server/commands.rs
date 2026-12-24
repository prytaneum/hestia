use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use api::backups::DownloadBackup;
use api::content::{ImportedContent, UploadContent};
use api::files::{ReadFile, WriteFile};
use api::packs::{CreateFromPackFile, UploadPack};
use api::protocol::{Envelope, Upload};
use api::servers::{FoundServer, IconDesign, ImportServer, Server, SetServerIcon};
use api::worlds::DownloadWorld;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use client::{ClientError, Package};
use common::error::ErrorPayload;
use minecraft::content::Content;
use minecraft::game::Side;
use serde::{Deserialize, Serialize};
use storage::Layout;
use tauri::ipc::Response;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use ts_rs::TS;
use uuid::Uuid;

use crate::command::CommandResult;
use crate::daemon::Remotes;
use crate::storage::Storage;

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

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn import_server_content(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    path: PathBuf,
) -> CommandResult<ImportedContent> {
    upload(&remotes, &remote, &path, |name| UploadContent {
        server,
        name,
    })
    .await
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PackInfo {
    pub name: String,
    pub version: String,
    pub game_version: String,
    pub loader: &'static str,
}

#[tauri::command]
#[tracing::instrument(skip(content), err(level = "warn", Debug))]
pub async fn inspect_server_pack(
    content: State<'_, Content>,
    path: PathBuf,
) -> CommandResult<PackInfo> {
    let manifest = content.read_pack(&path, Side::Server).await?;
    Ok(PackInfo {
        name: manifest.name,
        version: manifest.version,
        game_version: manifest.game_version,
        loader: manifest.loader.into(),
    })
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn import_server_pack(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    path: PathBuf,
    clean: bool,
) -> CommandResult<Server> {
    upload(&remotes, &remote, &path, |name| UploadPack {
        server,
        name,
        clean,
    })
    .await
}

#[tauri::command]
#[tracing::instrument(skip(remotes, server), err(level = "warn", Debug))]
pub async fn create_server_from_pack(
    remotes: State<'_, Remotes>,
    remote: String,
    path: PathBuf,
    server: CreateFromPackFile,
) -> CommandResult<Server> {
    upload(&remotes, &remote, &path, |_| server).await
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InspectedServer {
    pub path: PathBuf,
    pub root: String,
    pub name: String,
    pub size: u64,
    pub found: FoundServer,
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn inspect_server(
    remotes: State<'_, Remotes>,
    remote: String,
    path: PathBuf,
) -> CommandResult<InspectedServer> {
    let (files, found) = remotes.client(&remote)?.inspect(&path).await?;
    Ok(InspectedServer {
        path: files.path,
        root: files.root,
        name: files.name,
        size: files.size,
        found,
    })
}

#[tauri::command]
#[tracing::instrument(skip(remotes, server), err(level = "warn", Debug))]
pub async fn import_server(
    remotes: State<'_, Remotes>,
    remote: String,
    path: PathBuf,
    server: ImportServer,
) -> CommandResult<Server> {
    let client = remotes.client(&remote)?;
    let Package { reader, size } = Package::open(&path).await?;
    let route = ImportServer { size, ..server };
    Ok(client.upload(&route, reader, |_| {}).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn upload_server_file(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    folder: String,
    path: PathBuf,
) -> CommandResult<()> {
    upload(&remotes, &remote, &path, |name| WriteFile {
        server,
        path: format!("{folder}/{name}")
            .trim_start_matches('/')
            .to_owned(),
    })
    .await
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn download_server_file(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    path: String,
    target: PathBuf,
) -> CommandResult<()> {
    let client = remotes.client(&remote)?;
    let route = ReadFile { server, path };
    Ok(client.save(&route, &target, |_, _| {}).await?)
}

#[derive(Debug, Deserialize)]
pub struct RemoteFile {
    path: String,
    directory: bool,
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn download_server_files(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    files: Vec<RemoteFile>,
    folder: PathBuf,
) -> CommandResult<()> {
    let client = remotes.client(&remote)?;
    for RemoteFile { path, directory } in files {
        let target = vacant(&folder, &path, directory);
        let route = ReadFile {
            server: server.clone(),
            path,
        };
        client.save(&route, &target, |_, _| {}).await?;
    }
    Ok(())
}

fn vacant(folder: &Path, path: &str, directory: bool) -> PathBuf {
    let path = Path::new(path);
    let (stem, extension) = if directory {
        (path.file_name(), Some(OsStr::new("zip")))
    } else {
        (path.file_stem(), path.extension())
    };
    let stem = stem.unwrap_or_default().to_string_lossy();
    let extension =
        extension.map_or_default(|extension| format!(".{}", extension.to_string_lossy()));
    let mut target = folder.join(format!("{stem}{extension}"));
    let mut copy = 2;
    while target.exists() {
        target = folder.join(format!("{stem} ({copy}){extension}"));
        copy += 1;
    }
    target
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn download_server_world(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    world: String,
    target: PathBuf,
) -> CommandResult<()> {
    let client = remotes.client(&remote)?;
    let route = DownloadWorld { server, world };
    Ok(client.save(&route, &target, |_, _| {}).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn download_server_backup(
    remotes: State<'_, Remotes>,
    remote: String,
    backup: String,
    target: PathBuf,
) -> CommandResult<()> {
    let client = remotes.client(&remote)?;
    let route = DownloadBackup { backup };
    Ok(client.save(&route, &target, |_, _| {}).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn read_server_file(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    path: String,
) -> CommandResult<Response> {
    let mut bytes = Vec::new();
    remotes
        .client(&remote)?
        .download(&ReadFile { server, path }, &mut bytes, |_, _| {})
        .await?;
    Ok(Response::new(bytes))
}

#[tauri::command]
#[tracing::instrument(skip(remotes, image), err(level = "warn", Debug))]
pub async fn set_server_icon(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    image: String,
    design: Option<IconDesign>,
) -> CommandResult<Server> {
    let encoded = image
        .split_once(";base64,")
        .map_or(image.as_str(), |(_, encoded)| encoded);
    let bytes = STANDARD.decode(encoded).map_err(ErrorPayload::internal)?;
    let (background, symbol) = design
        .map(|design| (design.background, design.symbol))
        .unzip();
    let route = SetServerIcon {
        server,
        background,
        symbol,
    };
    Ok(remotes
        .client(&remote)?
        .upload(&route, std::io::Cursor::new(bytes), |_| {})
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes, text), err(level = "warn", Debug))]
pub async fn write_server_file(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    path: String,
    text: String,
) -> CommandResult<()> {
    let file = std::io::Cursor::new(text.into_bytes());
    Ok(remotes
        .client(&remote)?
        .upload(&WriteFile { server, path }, file, |_| {})
        .await?)
}

async fn upload<U: Upload>(
    remotes: &Remotes,
    remote: &str,
    path: &Path,
    route: impl FnOnce(String) -> U,
) -> CommandResult<<U::Response as Envelope>::Payload> {
    let name = path
        .file_name()
        .map_or_default(|name| name.to_string_lossy().into_owned());
    if path.is_dir() {
        return Err(ClientError::FolderUpload(name).into());
    }
    let file = tokio::fs::File::open(path)
        .await
        .map_err(ErrorPayload::internal)?;
    Ok(remotes
        .client(remote)?
        .upload(&route(name), file, |_| {})
        .await?)
}
