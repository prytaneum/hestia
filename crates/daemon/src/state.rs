use std::sync::Arc;

use crate::ApiError;
use crate::remote::RemoteAccess;

#[derive(Clone)]
pub struct AppState {
    remote: Option<Arc<RemoteAccess>>,
}

impl AppState {
    pub fn new(remote: Option<RemoteAccess>) -> Self {
        Self {
            remote: remote.map(Arc::new),
        }
    }

    pub fn remote(&self) -> Result<&RemoteAccess, ApiError> {
        self.remote.as_deref().ok_or(ApiError::RemoteDisabled)
    }
}
