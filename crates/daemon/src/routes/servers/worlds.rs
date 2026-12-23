use api::worlds::{DownloadWorld, ListWorlds, RemoveWorld, UseWorld, World};

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, DownloadBody, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, choose)
        .add(Access::Paired, remove)
        .download(Access::Paired, download);
}

async fn list(ctx: Ctx, ListWorlds { server }: ListWorlds, (): ()) -> Result<Vec<World>, ApiError> {
    let worlds = ctx.state.servers().worlds(&server).await?;
    Ok(worlds
        .into_iter()
        .map(|world| World {
            name: world.name,
            active: world.active,
            last_played: world.last_played,
        })
        .collect())
}

async fn choose(ctx: Ctx, UseWorld { server, world }: UseWorld, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().use_world(&server, &world).await?)
}

async fn remove(
    ctx: Ctx,
    RemoveWorld { server, world }: RemoveWorld,
    (): (),
) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove_world(&server, &world).await?)
}

async fn download(
    ctx: Ctx,
    DownloadWorld { server, world }: DownloadWorld,
) -> Result<DownloadBody, ApiError> {
    Ok(ctx.state.servers().open_world(&server, &world).await?)
}
