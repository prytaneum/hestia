use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use api::protocol::Endpoint;
use db::DaemonDatabase;
use minecraft::process::Direct;
use minecraft::server::{self, ServerManager};
use storage::{Layout, Platform, Roots, StorageError};
use tokio::sync::{mpsc, oneshot};

use crate::config::Config;
use crate::listener::Peer;
use crate::listener::{self, Listeners};
use crate::remote::RemoteAccess;
use crate::router::router;
use crate::state::{AppState, Exit};
use crate::toolkit::toolkit;
use crate::{Args, DaemonError};

const LOG_DIR: &str = "logs";
const STAGING_DIR: &str = "tmp";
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

pub async fn shim() -> Result<(), DaemonError> {
    server::shim::host(&Direct)
        .await
        .map_err(DaemonError::io("shim"))
}

pub async fn run(args: Args) -> Result<Exit, DaemonError> {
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
    let staging = dir.join(STAGING_DIR);
    clear(&staging)?;
    let toolkit = toolkit(&home, staging, db.content_sources())?;
    let content = toolkit.content.clone();
    let backups = config
        .backups
        .map_or_else(|| home.backups(), |dir| home.root().join(dir));
    let servers = ServerManager::new(db, home.servers(), backups, toolkit);

    let Listeners { incoming, sockets } =
        listener::bind(&config.hosts, acceptor.as_ref(), args.group_socket).await?;
    let (exit, requested) = mpsc::unbounded_channel();
    let (exiting, exited) = oneshot::channel();
    let state = AppState::new(home, remote, servers, content, exit);
    if let Err(error) = state.servers().restore().await {
        tracing::error!(%error, "cannot restore the running servers");
    }
    tokio::spawn(state.servers().clone().run_schedule());
    let app = router(state.clone()).into_make_service_with_connect_info::<Peer>();
    axum::serve(incoming, app)
        .with_graceful_shutdown(async move {
            let _ = exiting.send(shutdown(state, requested).await);
        })
        .await
        .map_err(DaemonError::io("server"))?;
    drop(sockets);
    let exit = exited.await.unwrap_or(Exit::Stop);
    tracing::info!(?exit, "daemon stopped");
    Ok(exit)
}

async fn shutdown(state: AppState, mut requested: mpsc::UnboundedReceiver<Exit>) -> Exit {
    let exit = tokio::select! {
        _ = tokio::signal::ctrl_c() => Exit::Stop,
        exit = signalled() => exit,
        Some(exit) = requested.recv() => exit,
    };
    tracing::info!(?exit, "shutting down");
    match exit {
        Exit::Stop => state.servers().shutdown().await,
        Exit::Detach | Exit::Reload => state.servers().detach().await,
    }
    exit
}

fn clear(dir: &Path) -> Result<(), DaemonError> {
    match std::fs::remove_dir_all(dir) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(DaemonError::io(dir.display())(error))
        }
        _ => Ok(()),
    }
}

#[cfg(unix)]
async fn signalled() -> Exit {
    use tokio::signal::unix::{SignalKind, signal};

    match (
        signal(SignalKind::terminate()),
        signal(SignalKind::user_defined2()),
    ) {
        (Ok(mut terminate), Ok(mut reload)) => tokio::select! {
            _ = terminate.recv() => Exit::Stop,
            _ = reload.recv() => Exit::Reload,
        },
        (Err(error), _) | (_, Err(error)) => {
            tracing::warn!(%error, "cannot listen for signals");
            std::future::pending().await
        }
    }
}

#[cfg(not(unix))]
async fn signalled() -> Exit {
    std::future::pending().await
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
