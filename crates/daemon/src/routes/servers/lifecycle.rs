use api::servers::{InstallServer, KillServer, RestartServer, Server, StartServer, StopServer};

use super::server::wire;
use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, install)
        .add(Access::Paired, start)
        .add(Access::Paired, stop)
        .add(Access::Paired, restart)
        .add(Access::Paired, kill);
}

async fn install(
    ctx: Ctx,
    InstallServer { server }: InstallServer,
    (): (),
) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().install(&server).await?))
}

async fn start(ctx: Ctx, StartServer { server }: StartServer, (): ()) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().start(&server).await?))
}

async fn stop(ctx: Ctx, StopServer { server }: StopServer, (): ()) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().stop(&server).await?))
}

async fn restart(
    ctx: Ctx,
    RestartServer { server }: RestartServer,
    (): (),
) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().restart(&server).await?))
}

async fn kill(ctx: Ctx, KillServer { server }: KillServer, (): ()) -> Result<Server, ApiError> {
    Ok(wire(ctx.state.servers().kill(&server).await?))
}
