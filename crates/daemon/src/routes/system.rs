use std::io;
use std::path::PathBuf;
use std::sync::LazyLock;

use api::system::{
    DiskUsage, GetDiskUsage, GetVersion, Ping, ServerDiskUsage, Shutdown, ShutdownOptions, Version,
};
use storage::usage::size;

use crate::DaemonError;
use crate::error::ApiError;
use crate::listener::Peer;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};
use crate::state::Exit;

static EXECUTABLE: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    let path = std::env::current_exe().ok()?;
    Some(common::fs::canonical(&path).unwrap_or(path))
});

pub fn register(routes: &mut Routes) {
    LazyLock::force(&EXECUTABLE);
    routes
        .add(Access::Public, ping)
        .add(Access::Paired, version)
        .add(Access::Paired, disk_usage)
        .add(Access::Local, shutdown);
}

async fn ping(_: Ctx, _: Ping, (): ()) -> Result<(), ApiError> {
    Ok(())
}

async fn version(ctx: Ctx, _: GetVersion, (): ()) -> Result<Version, ApiError> {
    let mut version = Version::current(env!("CARGO_PKG_VERSION"));
    if matches!(ctx.peer, Peer::Local) {
        version.executable.clone_from(&EXECUTABLE);
    }
    Ok(version)
}

async fn disk_usage(ctx: Ctx, _: GetDiskUsage, (): ()) -> Result<DiskUsage, ApiError> {
    let servers = ctx.state.servers().processes().await?;
    let home = ctx.state.home().clone();
    let usage = tokio::task::spawn_blocking(move || DiskUsage {
        servers: servers
            .into_iter()
            .map(|server| ServerDiskUsage {
                id: server.id,
                name: server.name,
                size: size(&home.server(&server.id.to_string())),
            })
            .collect(),
        game_files: size(home.meta().root()),
        java: size(&home.java()),
        cache: size(&home.cache()),
    })
    .await
    .map_err(|error| DaemonError::io("disk usage")(io::Error::other(error)))?;
    Ok(usage)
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
