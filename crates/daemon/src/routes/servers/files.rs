use api::files::{
    CreateFolder, FileEntry, FileTarget, ListFiles, MoveFile, ReadFile, RemoveFile, WriteFile,
};
use tokio::io::AsyncRead;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, DownloadBody, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, create_folder)
        .add(Access::Paired, rename)
        .add(Access::Paired, remove)
        .download(Access::Paired, read)
        .upload(Access::Paired, write);
}

async fn list(
    ctx: Ctx,
    ListFiles { server, path }: ListFiles,
    (): (),
) -> Result<Vec<FileEntry>, ApiError> {
    let files = ctx.state.servers().files(&server, &path).await?;
    Ok(files
        .into_iter()
        .map(|file| FileEntry {
            name: file.name,
            directory: file.directory,
            size: file.size,
            modified: file.modified,
        })
        .collect())
}

async fn create_folder(
    ctx: Ctx,
    CreateFolder { server, path }: CreateFolder,
    (): (),
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().create_folder(&server, &path).await?)
}

async fn rename(
    ctx: Ctx,
    MoveFile { server, path }: MoveFile,
    FileTarget { to }: FileTarget,
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().move_file(&server, &path, &to).await?)
}

async fn remove(ctx: Ctx, RemoveFile { server, path }: RemoveFile, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove_file(&server, &path).await?)
}

async fn read(ctx: Ctx, ReadFile { server, path }: ReadFile) -> Result<DownloadBody, ApiError> {
    Ok(ctx.state.servers().open_file(&server, &path).await?)
}

async fn write(
    ctx: Ctx,
    WriteFile { server, path }: WriteFile,
    file: impl AsyncRead + Send + Unpin,
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().write_file(&server, &path, file).await?)
}
