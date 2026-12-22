use api::system::{GetVersion, Ping, Shutdown, Version};

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Public, ping)
        .add(Access::Paired, version)
        .add(Access::Local, shutdown);
}

async fn ping(_: Ctx, _: Ping, (): ()) -> Result<(), ApiError> {
    Ok(())
}

async fn version(_: Ctx, _: GetVersion, (): ()) -> Result<Version, ApiError> {
    Ok(Version::current(env!("CARGO_PKG_VERSION")))
}

async fn shutdown(ctx: Ctx, _: Shutdown, (): ()) -> Result<(), ApiError> {
    tracing::info!("shutdown requested");
    ctx.state.request_shutdown();
    Ok(())
}
