use std::num::NonZeroU32;

use api::packs::{
    BlockedFile, CreateFromPack, GetPack, GetPackUpdate, InstallPack, NewPackServer, Pack,
    PackLink, PackRequest, PackUpdate, UnlinkPack, UploadPack,
};
use api::servers::Server;
use minecraft::content::InstallRequest;
use minecraft::server as domain;
use tokio::io::AsyncRead;

use super::content::provider;
use super::server::{ports, wire};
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
        .upload(Access::Paired, upload);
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
    }))
}

async fn install(
    ctx: Ctx,
    InstallPack { server }: InstallPack,
    request: PackRequest,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    let request = domain_request(request);
    Ok(wire(servers.install_pack(&server, request).await?))
}

async fn create_server(
    ctx: Ctx,
    _: CreateFromPack,
    new: NewPackServer,
) -> Result<Server, ApiError> {
    let server = ctx
        .state
        .servers()
        .create_from_pack(domain::NewPackServer {
            pack: domain_request(new.pack),
            name: new.name,
            ports: ports(new.ports),
            memory_max: new.memory_max.map(NonZeroU32::get),
            eula: new.eula,
        })
        .await?;
    Ok(wire(server))
}

async fn upload(
    ctx: Ctx,
    UploadPack { server, name }: UploadPack,
    file: impl AsyncRead + Send + Unpin,
) -> Result<Server, ApiError> {
    let servers = ctx.state.servers();
    Ok(wire(servers.import_pack(&server, &name, file).await?))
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
    }))
}

fn domain_request(request: PackRequest) -> InstallRequest {
    InstallRequest {
        provider: provider(&request.provider),
        project_id: request.project_id,
        version_id: request.version_id,
    }
}
