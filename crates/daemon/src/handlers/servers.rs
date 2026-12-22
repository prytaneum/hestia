use std::collections::BTreeMap;

use api::servers::{
    CreateServer, GetProperties, GetServer, ListServers, NewServer, Property, RemoveServer, Server,
    ServerUpdate, UpdateProperties, UpdateServer,
};
use common::pagination::Paginated;
use minecraft::server as domain;

use crate::ApiError;
use crate::http::{Access, Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, create)
        .add(Access::Paired, get)
        .add(Access::Paired, update)
        .add(Access::Paired, remove)
        .add(Access::Paired, properties)
        .add(Access::Paired, update_properties);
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
            },
        )
        .await?;
    Ok(wire(server))
}

async fn remove(ctx: Ctx, RemoveServer { server }: RemoveServer, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove(&server).await?)
}

async fn properties(
    ctx: Ctx,
    GetProperties { server }: GetProperties,
    (): (),
) -> Result<Vec<Property>, ApiError> {
    let properties = ctx.state.servers().properties(&server).await?;
    Ok(properties.into_iter().map(wire_property).collect())
}

async fn update_properties(
    ctx: Ctx,
    UpdateProperties { server }: UpdateProperties,
    changes: BTreeMap<String, Option<String>>,
) -> Result<Vec<Property>, ApiError> {
    let properties = ctx.state.servers().set_properties(&server, changes).await?;
    Ok(properties.into_iter().map(wire_property).collect())
}

fn wire(server: domain::Server) -> Server {
    Server {
        id: server.id,
        name: server.name,
        software: server.software,
        game_version: server.game_version,
        created_at: server.created_at,
    }
}

fn wire_property(property: domain::Property) -> Property {
    Property {
        key: property.key,
        value: property.value,
    }
}
