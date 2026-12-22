use api::servers::{CreateServer, NewServer, Server};
use minecraft::server as domain;

use crate::ApiError;
use crate::http::{Access, Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes.add(Access::Paired, create);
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

fn wire(server: domain::Server) -> Server {
    Server {
        id: server.id,
        name: server.name,
        software: server.software,
        game_version: server.game_version,
        created_at: server.created_at,
    }
}
