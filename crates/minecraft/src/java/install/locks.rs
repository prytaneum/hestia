use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

use crate::java::RuntimeId;

#[derive(Default)]
pub(super) struct Locks {
    held: Mutex<HashMap<RuntimeId, Arc<AsyncMutex<()>>>>,
}

impl Locks {
    pub(super) async fn acquire(&self, id: &RuntimeId) -> OwnedMutexGuard<()> {
        let lock = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(id.clone())
            .or_default()
            .clone();
        lock.lock_owned().await
    }
}
