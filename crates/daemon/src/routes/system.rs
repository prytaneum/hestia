use api::system::{GetVersion, Ping, Shutdown, ShutdownOptions, Version};

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};
use crate::state::Exit;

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

async fn shutdown(ctx: Ctx, _: Shutdown, options: ShutdownOptions) -> Result<(), ApiError> {
    tracing::info!(?options, "shutdown requested");
    ctx.state.request_exit(if options.keep_servers {
        Exit::Detach
    } else {
        Exit::Stop
    });
    Ok(())
}
