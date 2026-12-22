use std::sync::Arc;

use minecraft::server::ServerManager;
use tokio::sync::Notify;

use crate::error::RequestError;
use crate::remote::RemoteAccess;

#[derive(Clone)]
pub struct AppState {
    remote: Option<Arc<RemoteAccess>>,
    servers: Arc<ServerManager>,
    shutdown: Arc<Notify>,
}

impl AppState {
    pub fn new(remote: Option<RemoteAccess>, servers: ServerManager) -> Self {
        Self {
            remote: remote.map(Arc::new),
            servers: Arc::new(servers),
            shutdown: Arc::new(Notify::new()),
        }
    }

    pub fn servers(&self) -> &ServerManager {
        &self.servers
    }

    pub fn request_shutdown(&self) {
        self.shutdown.notify_one();
    }

    pub async fn shutdown_requested(&self) {
        self.shutdown.notified().await;
    }

    pub fn remote(&self) -> Result<&RemoteAccess, RequestError> {
        self.remote.as_deref().ok_or(RequestError::RemoteDisabled)
    }
}
