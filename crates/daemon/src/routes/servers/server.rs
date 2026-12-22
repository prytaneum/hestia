use std::num::NonZeroU32;

use api::servers::{
    CreateServer, GetServer, ListServers, NewServer, RemoveServer, Server, ServerStatus,
    ServerUpdate, UpdateServer,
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
        .add(Access::Paired, remove);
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
            game_version: new.game_version,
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

pub fn wire(server: domain::Server) -> Server {
    Server {
        id: server.id,
        name: server.name,
        software: server.software,
        game_version: server.game_version,
        memory_max: server.memory_max,
        jvm_args: server.jvm_args,
        created_at: server.created_at,
        status: status(server.status),
    }
}

pub fn status(status: domain::ServerStatus) -> ServerStatus {
    match status {
        domain::ServerStatus::Stopped => ServerStatus::Stopped,
        domain::ServerStatus::Preparing => ServerStatus::Preparing,
        domain::ServerStatus::Starting => ServerStatus::Starting,
        domain::ServerStatus::Running => ServerStatus::Running,
        domain::ServerStatus::Stopping => ServerStatus::Stopping,
        domain::ServerStatus::Failed { error } => ServerStatus::Failed { error },
    }
}
