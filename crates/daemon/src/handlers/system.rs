use api::system::{GetVersion, Ping, Version};

use crate::ApiError;
use crate::http::{Access, Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Public, ping)
        .add(Access::Paired, version);
}

async fn ping(_: Ctx, _: Ping, (): ()) -> Result<(), ApiError> {
    Ok(())
}

async fn version(_: Ctx, _: GetVersion, (): ()) -> Result<Version, ApiError> {
    Ok(Version::current(env!("CARGO_PKG_VERSION")))
}
