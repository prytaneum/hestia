use std::sync::Arc;

use tokio::sync::Notify;

use crate::ApiError;
use crate::remote::RemoteAccess;

#[derive(Clone)]
pub struct AppState {
    remote: Option<Arc<RemoteAccess>>,
    shutdown: Arc<Notify>,
}

impl AppState {
    pub fn new(remote: Option<RemoteAccess>) -> Self {
        Self {
            remote: remote.map(Arc::new),
            shutdown: Arc::new(Notify::new()),
        }
    }

    pub fn request_shutdown(&self) {
        self.shutdown.notify_one();
    }

    pub async fn shutdown_requested(&self) {
        self.shutdown.notified().await;
    }

    pub fn remote(&self) -> Result<&RemoteAccess, ApiError> {
        self.remote.as_deref().ok_or(ApiError::RemoteDisabled)
    }
}
