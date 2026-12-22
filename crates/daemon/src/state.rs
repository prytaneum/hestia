use std::sync::Arc;

use minecraft::content::Content;
use minecraft::server::ServerManager;
use tokio::sync::mpsc;

use crate::error::RequestError;
use crate::remote::RemoteAccess;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Stop,
    Detach,
    Reload,
}

#[derive(Clone)]
pub struct AppState {
    remote: Option<Arc<RemoteAccess>>,
    servers: Arc<ServerManager>,
    content: Arc<Content>,
    exit: mpsc::UnboundedSender<Exit>,
}

impl AppState {
    pub fn new(
        remote: Option<RemoteAccess>,
        servers: ServerManager,
        content: Arc<Content>,
        exit: mpsc::UnboundedSender<Exit>,
    ) -> Self {
        Self {
            remote: remote.map(Arc::new),
            servers: Arc::new(servers),
            content,
            exit,
        }
    }

    pub fn servers(&self) -> &Arc<ServerManager> {
        &self.servers
    }

    pub fn content(&self) -> &Content {
        &self.content
    }

    pub fn request_exit(&self, exit: Exit) {
        let _ = self.exit.send(exit);
    }

    pub fn remote(&self) -> Result<&RemoteAccess, RequestError> {
        self.remote.as_deref().ok_or(RequestError::RemoteDisabled)
    }
}
