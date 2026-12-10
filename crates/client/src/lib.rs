//! Typed client SDK: a Session and one facade per domain. Front-ends drive the
//! daemon only through here — never by linking the engine.

mod facades;
mod session;
mod spawn;
pub mod transport;

use std::path::Path;

pub use facades::{
    Accounts, App, Cache, Config, Content, Daemon, Entry, Files, Host, Instance, Java, Jobs,
    LaunchOptions, Modpack, Net, Plugin, Process, ProcessEvent, Screenshot, Server, Skins, Sync,
    Tasks, Transfer,
};
pub use transport::error::IpcError;
pub use transport::protocol::Event;

pub mod errors {
    pub use proto::error::code::{NOT_FOUND, UNAUTHORIZED};
}
pub use session::{job_id, must, Listener, Session};

/// Re-export `proto` so front-ends need only depend on `client`.
pub use proto;

/// The daemon's `ErrorInfo` when the error carries one, else `Internal` with
/// the transport's message.
pub fn error_info(error: &IpcError) -> proto::error::ErrorInfo {
    if let IpcError::Daemon { info, .. } = error {
        if let Ok(parsed) = serde_json::from_value::<proto::error::ErrorInfo>(info.clone()) {
            return parsed;
        }
    }
    proto::error::ErrorInfo::Internal {
        detail: error.to_string(),
    }
}

/// A connection to the daemon plus the typed facades over it.
pub struct Client {
    session: Session,
}

impl Client {
    /// Drive a daemon over an already-established connection.
    pub fn over(connection: transport::Connection) -> Client {
        Client {
            session: Session::new(connection),
        }
    }

    /// Connect to a running daemon. Never spawns — use [`Client::start`] for that.
    pub async fn connect() -> Result<Client, IpcError> {
        let endpoint = transport::endpoint::default_endpoint();
        let conn = transport::connect(&endpoint).await?;
        tracing::debug!(endpoint = %endpoint.display(), "connected to the daemon");
        Ok(Client::over(conn))
    }

    /// Start the daemon if not already running, then connect. The one path
    /// that spawns `hestiad` — every explicit start action routes through here.
    pub async fn start() -> Result<Client, IpcError> {
        let endpoint = transport::endpoint::default_endpoint();
        let conn = match transport::connect(&endpoint).await {
            Ok(conn) => conn,
            Err(_) => {
                tracing::debug!(endpoint = %endpoint.display(), "daemon not running; starting it");
                spawn::spawn_daemon()?;
                spawn::connect_with_retry(&endpoint)
                    .await
                    .ok_or(IpcError::ConnectionLost)?
            }
        };
        Ok(Client::over(conn))
    }

    /// Connect to a daemon listening on `endpoint` (no auto-spawn).
    pub async fn connect_to(endpoint: &Path) -> Result<Client, IpcError> {
        Ok(Client::over(transport::connect(endpoint).await?))
    }

    pub fn session(&self) -> &Session {
        &self.session
    }
}

macro_rules! accessors {
    ($($name:ident: $facade:ident),+ $(,)?) => {
        impl Client {
            $(
                pub fn $name(&self) -> $facade<'_> {
                    $facade {
                        session: &self.session,
                    }
                }
            )+
        }
    };
}

accessors!(
    accounts: Accounts,
    app: App,
    cache: Cache,
    config: Config,
    content: Content,
    daemon: Daemon,
    entry: Entry,
    files: Files,
    host: Host,
    instance: Instance,
    java: Java,
    jobs: Jobs,
    modpack: Modpack,
    net: Net,
    plugin: Plugin,
    process: Process,
    screenshot: Screenshot,
    server: Server,
    skins: Skins,
    sync: Sync,
    tasks: Tasks,
    transfer: Transfer,
);
