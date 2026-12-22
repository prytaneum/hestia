use std::sync::Arc;
use std::time::Duration;

use client::{Client, ClientError};
use tokio::sync::watch;

const RECONNECT_DELAY: Duration = Duration::from_secs(5);

pub struct Session {
    client: Arc<Client>,
    wake: watch::Receiver<()>,
}

impl Session {
    pub(super) fn new(client: Arc<Client>, wake: watch::Receiver<()>) -> Self {
        Self { client, wake }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub async fn recover(&mut self, error: &ClientError) -> bool {
        let refused = matches!(
            error,
            ClientError::Daemon { .. } | ClientError::NotPaired(_)
        );
        !refused && self.wait().await
    }

    pub(super) async fn wait(&mut self) -> bool {
        let woken = tokio::time::timeout(RECONNECT_DELAY, self.wake.changed()).await;
        !matches!(woken, Ok(Err(_)))
    }
}
