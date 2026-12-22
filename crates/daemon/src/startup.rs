use std::path::{Path, PathBuf};

use api::protocol::Endpoint;
use db::DaemonDatabase;
use minecraft::server::ServerManager;
use storage::{Layout, Platform, Roots, StorageError};

use crate::config::Config;
use crate::listener::Peer;
use crate::listener::{self, Listeners};
use crate::remote::RemoteAccess;
use crate::router::router;
use crate::state::AppState;
use crate::{Args, DaemonError};

const LOG_DIR: &str = "logs";
const DB_FILE: &str = "daemon.db";

fn roots() -> Result<Roots, DaemonError> {
    Ok(Roots::new(&Platform::current()?))
}

pub fn home() -> Result<Layout, DaemonError> {
    Ok(Layout::new(storage::current(&roots()?)?.home))
}

pub fn log_dir() -> Result<PathBuf, DaemonError> {
    Ok(home()?.daemon().join(LOG_DIR))
}

pub async fn run(args: Args) -> Result<(), DaemonError> {
    let home = home()?;
    let _lock = home.open_daemon().map_err(|error| match error {
        StorageError::Locked(dir) => DaemonError::HomeInUse(dir.display().to_string()),
        error => error.into(),
    })?;
    let dir = home.daemon();
    ensure_private_dir(&dir)?;
    let mut config = Config::load(&home, &roots()?.daemon())?;
    if !args.hosts.is_empty() {
        config.hosts = args.hosts;
    }

    let tcp_port = config.hosts.iter().find_map(|host| match host {
        Endpoint::Tcp { port, .. } => Some(*port),
        Endpoint::Unix(_) | Endpoint::Pipe(_) => None,
    });
    let remote = tcp_port
        .map(|port| RemoteAccess::open(&dir, port))
        .transpose()?;
    let acceptor = remote.as_ref().map(RemoteAccess::acceptor).transpose()?;
    if let Some(remote) = &remote {
        tracing::info!(fingerprint = %remote.fingerprint(), "remote access enabled");
    }

    let db = DaemonDatabase::open(&dir.join(DB_FILE)).await?;
    let servers = ServerManager::new(db, home.servers());

    let Listeners { incoming, sockets } =
        listener::bind(&config.hosts, acceptor.as_ref(), args.group_socket).await?;
    let state = AppState::new(remote, servers);
    let app = router(state.clone()).into_make_service_with_connect_info::<Peer>();
    axum::serve(incoming, app)
        .with_graceful_shutdown(shutdown(state))
        .await
        .map_err(DaemonError::io("server"))?;
    drop(sockets);
    tracing::info!("daemon stopped");
    Ok(())
}

async fn shutdown(state: AppState) {
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        () = terminate() => {}
        () = state.shutdown_requested() => {}
    }
    tracing::info!("shutting down");
}

#[cfg(unix)]
async fn terminate() {
    use tokio::signal::unix::{SignalKind, signal};

    match signal(SignalKind::terminate()) {
        Ok(mut terminate) => {
            terminate.recv().await;
        }
        Err(error) => {
            tracing::warn!(%error, "cannot listen for SIGTERM");
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(not(unix))]
async fn terminate() {
    std::future::pending::<()>().await;
}

#[cfg(unix)]
const DIR_MODE: u32 = 0o700;

pub fn ensure_private_dir(path: &Path) -> Result<(), DaemonError> {
    std::fs::create_dir_all(path).map_err(DaemonError::io(path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(path, std::fs::Permissions::from_mode(DIR_MODE))
            .map_err(DaemonError::io(path.display()))?;
    }
    Ok(())
}
