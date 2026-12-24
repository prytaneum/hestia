use std::num::{NonZeroU16, NonZeroU32};

use api::packs::{
    BlockedFile, CreateFromPack, CreateFromPackFile, GetPack, GetPackUpdate, InstallPack,
    NewPackServer, Pack, PackLink, PackRequest, PackUpdate, UnlinkPack, UploadPack,
};
use api::servers::Server;
use minecraft::content::{ContentKind, InstallRequest};
use minecraft::server as domain;
use tokio::io::AsyncRead;

use super::content::provider;
use super::server::wire;
use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, get)
        .add(Access::Paired, install)
        .add(Access::Paired, create_server)
        .add(Access::Paired, unlink)
        .add(Access::Paired, update)
        .upload(Access::Paired, upload)
        .upload(Access::Paired, create_from_file);
}

async fn get(ctx: Ctx, GetPack { server }: GetPack, (): ()) -> Result<Option<Pack>, ApiError> {
    let pack = ctx.state.servers().pack(&server).await?;
    Ok(pack.map(|pack| Pack {
        name: pack.name,
        version: pack.version,
        link: pack.link.map(|link| PackLink {
            provider: link.provider.to_string(),
            project_id: link.project_id,
            version_id: link.version_id,
            icon_url: link.icon_url,
            url: link.url,
        }),
        blocked: pack
            .blocked
            .into_iter()
            .map(|file| BlockedFile {
                name: file.name,
                url: file.url,
            })
            .collect(),
        files: pack.files,
    }))
}

async fn install(
    ctx: Ctx,
    InstallPack { server, clean }: InstallPack,
    request: PackRequest,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    let request = domain_request(&ctx, request)?;
    Ok(wire(servers.install_pack(&server, request, clean).await?))
}

async fn create_server(
    ctx: Ctx,
    _: CreateFromPack,
    new: NewPackServer,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    let request = domain_request(&ctx, new.pack)?;
    let server = domain::NewPackServer {
        name: new.name,
        port: new.port.map(NonZeroU16::get),
        memory_max: new.memory_max.map(NonZeroU32::get),
        eula: new.eula,
    };
    Ok(wire(servers.create_from_pack(server, request).await?))
}

async fn upload(
    ctx: Ctx,
    UploadPack {
        server,
        name,
        clean,
    }: UploadPack,
    file: impl AsyncRead + Send + Unpin,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    Ok(wire(
        servers.import_pack(&server, &name, clean, file).await?,
    ))
}

async fn create_from_file(
    ctx: Ctx,
    new: CreateFromPackFile,
    file: impl AsyncRead + Send + Unpin,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    let server = domain::NewPackServer {
        name: new.name,
        port: new.port.map(NonZeroU16::get),
        memory_max: new.memory_max.map(NonZeroU32::get),
        eula: new.eula,
    };
    Ok(wire(servers.create_from_pack_file(server, file).await?))
}

async fn unlink(ctx: Ctx, UnlinkPack { server }: UnlinkPack, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().unlink_pack(&server).await?)
}

async fn update(
    ctx: Ctx,
    GetPackUpdate { server }: GetPackUpdate,
    (): (),
) -> Result<Option<PackUpdate>, ApiError> {
    let version = ctx.state.servers().pack_update(&server).await?;
    Ok(version.map(|version| PackUpdate {
        version_id: version.id,
        version: version.number,
        loaders: version.loaders,
        game_versions: version.game_versions,
        server_pack_size: version.server_pack.map(|file| file.size),
    }))
}

fn domain_request(ctx: &Ctx, request: PackRequest) -> Result<InstallRequest, ApiError> {
    let requested = request.provider.as_deref().map(provider);
    Ok(InstallRequest {
        provider: ctx
            .state
            .content()
            .provider(requested, ContentKind::Modpack)?,
        project_id: request.project_id,
        version_id: request.version_id,
    })
}
