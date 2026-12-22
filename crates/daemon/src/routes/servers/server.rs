use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use api::servers::{
    CreateServer, GetServer, ListServers, ListSoftwareVersions, NewServer, RemoveServer, Server,
    ServerStatus, ServerUpdate, SoftwareVersion, UpdateServer,
};
use common::pagination::Paginated;
use minecraft::server as domain;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, create)
        .add(Access::Paired, get)
        .add(Access::Paired, update)
        .add(Access::Paired, remove)
        .add(Access::Paired, versions);
}

async fn list(
    ctx: Ctx,
    ListServers(page): ListServers,
    (): (),
) -> Result<Paginated<Server>, ApiError> {
    Ok(ctx.state.servers().list(page).await?.map(wire))
}

async fn create(ctx: Ctx, _: CreateServer, new: NewServer) -> Result<Server, ApiError> {
    let server = ctx
        .state
        .servers()
        .create(domain::NewServer {
            name: new.name,
            software: new.software,
            software_version: new.software_version,
            game_version: new.game_version,
            ports: ports(new.ports),
            memory_max: new.memory_max.map(NonZeroU32::get),
            jvm_args: new.jvm_args,
            eula: new.eula,
        })
        .await?;
    Ok(wire(server))
}

async fn get(ctx: Ctx, GetServer { server }: GetServer, (): ()) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().get(&server).await?))
}

async fn update(
    ctx: Ctx,
    UpdateServer { server }: UpdateServer,
    update: ServerUpdate,
) -> Result<Server, ApiError> {
    let server = ctx
        .state
        .servers()
        .update(
            &server,
            domain::ServerUpdate {
                name: update.name,
                game_version: update.game_version,
                software_version: update.software_version,
                ports: ports(update.ports),
                memory_max: update.memory_max.map(NonZeroU32::get),
                jvm_args: update.jvm_args,
            },
        )
        .await?;
    Ok(wire(server))
}

async fn remove(ctx: Ctx, RemoveServer { server }: RemoveServer, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove(&server).await?)
}

async fn versions(
    ctx: Ctx,
    ListSoftwareVersions {
        software,
        game_version,
    }: ListSoftwareVersions,
    (): (),
) -> Result<Vec<SoftwareVersion>, ApiError> {
    let servers = ctx.state.servers();
    let versions = servers.software_versions(&software, &game_version).await?;
    Ok(versions
        .into_iter()
        .map(|version| SoftwareVersion {
            id: version.id,
            stable: version.stable,
        })
        .collect())
}

fn ports(ports: BTreeMap<String, NonZeroU16>) -> domain::Ports {
    ports
        .into_iter()
        .map(|(name, port)| (name, port.get()))
        .collect()
}

pub fn wire(server: domain::Server) -> Server {
    Server {
        id: server.id,
        name: server.name,
        software: server.software,
        software_version: server.software_version,
        game_version: server.game_version,
        ports: server.ports,
        memory_max: server.memory_max,
        jvm_args: server.jvm_args,
        created_at: server.created_at,
        status: status(server.status),
    }
}

pub fn status(status: domain::ServerStatus) -> ServerStatus {
    match status {
        domain::ServerStatus::Stopped => ServerStatus::Stopped,
        domain::ServerStatus::Resolving => ServerStatus::Resolving,
        domain::ServerStatus::Java { done, total } => ServerStatus::Java { done, total },
        domain::ServerStatus::Downloading { done, total } => {
            ServerStatus::Downloading { done, total }
        }
        domain::ServerStatus::Processing => ServerStatus::Processing,
        domain::ServerStatus::Starting => ServerStatus::Starting,
        domain::ServerStatus::Running => ServerStatus::Running,
        domain::ServerStatus::Stopping => ServerStatus::Stopping,
        domain::ServerStatus::Failed { error } => ServerStatus::Failed { error },
    }
}
