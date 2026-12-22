use std::process::Child;
use std::time::{Duration, Instant};

use api::events::WatchEvents;
use api::system::{GetVersion, Shutdown, ShutdownOptions, Version};

use super::launch::{self, Launch};
use super::{LocalStatus, autostart, binary};
use crate::{Client, ClientError, Connection, ContextStore};

const PROBE_TIMEOUT: Duration = Duration::from_secs(2);
const START_TIMEOUT: Duration = Duration::from_secs(10);
const STOP_TIMEOUT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(200);

#[derive(Debug, Clone)]
pub struct LocalDaemon {
    store: ContextStore,
}

impl LocalDaemon {
    pub fn new(store: &ContextStore) -> Self {
        Self {
            store: store.without_system(),
        }
    }

    pub fn is_installed() -> bool {
        binary::locate().is_some()
    }

    pub async fn status(&self) -> Result<LocalStatus, ClientError> {
        if let Some(version) = self.version().await? {
            return Ok(LocalStatus::Running { version });
        }
        Ok(match binary::locate() {
            Some(_) => LocalStatus::Stopped,
            None => LocalStatus::NotInstalled,
        })
    }

    pub async fn start(&self) -> Result<LocalStatus, ClientError> {
        if let Some(version) = self.version().await? {
            return Ok(LocalStatus::Running { version });
        }
        let binary = binary::locate().ok_or(ClientError::DaemonNotInstalled)?;
        let mut child = match launch::launch(&binary).map_err(ClientError::io(binary.display()))? {
            Launch::Service => {
                tracing::info!("hestiad user service started");
                None
            }
            Launch::Process(child) => {
                tracing::info!(binary = %binary.display(), pid = child.id(), "hestiad spawned");
                Some(child)
            }
        };
        let deadline = Instant::now() + START_TIMEOUT;
        loop {
            if let Some(version) = self.version().await? {
                if let Some(child) = child {
                    reap(child);
                }
                return Ok(LocalStatus::Running { version });
            }
            if let Some(status) = child
                .as_mut()
                .map(Child::try_wait)
                .transpose()
                .map_err(ClientError::io(binary.display()))?
                .flatten()
            {
                return Err(ClientError::DaemonExited(status.to_string()));
            }
            if Instant::now() >= deadline {
                if let Some(child) = child {
                    reap(child);
                }
                return Err(ClientError::DaemonStartTimeout);
            }
            tokio::time::sleep(POLL).await;
        }
    }

    pub async fn stop(&self) -> Result<bool, ClientError> {
        self.exit(ShutdownOptions::default()).await
    }

    pub async fn detach(&self) -> Result<bool, ClientError> {
        self.exit(ShutdownOptions { keep_servers: true }).await
    }

    pub async fn restart(&self) -> Result<LocalStatus, ClientError> {
        self.detach().await?;
        self.start().await
    }

    async fn exit(&self, options: ShutdownOptions) -> Result<bool, ClientError> {
        if self.version().await?.is_none() {
            return Ok(false);
        }
        match self.client()?.send(&Shutdown {}, &options).await {
            Ok(()) | Err(ClientError::Request(_) | ClientError::Protocol(_)) => {}
            Err(error) => return Err(error),
        }
        tracing::info!("hestiad asked to stop");
        let deadline = Instant::now() + STOP_TIMEOUT;
        while self.version().await?.is_some() {
            if Instant::now() >= deadline {
                return Err(ClientError::DaemonStopTimeout);
            }
            tokio::time::sleep(POLL).await;
        }
        Ok(true)
    }

    pub async fn events(&self) -> Result<Connection<WatchEvents>, ClientError> {
        self.client()?.open(&WatchEvents {}).await
    }

    pub fn autostart(&self) -> Result<bool, ClientError> {
        match binary::locate() {
            Some(binary) => autostart::enabled(&binary),
            None => Ok(false),
        }
    }

    pub fn set_autostart(&self, on: bool) -> Result<(), ClientError> {
        let binary = binary::locate().ok_or(ClientError::DaemonNotInstalled)?;
        autostart::set(&binary, on)
    }

    fn client(&self) -> Result<Client, ClientError> {
        Client::new(&self.store.local()?)
    }

    async fn version(&self) -> Result<Option<Version>, ClientError> {
        let client = self.client()?;
        match tokio::time::timeout(PROBE_TIMEOUT, client.send(&GetVersion {}, &())).await {
            Ok(Ok(version)) => Ok(Some(version)),
            Ok(Err(
                ClientError::Unreachable { .. }
                | ClientError::Request(_)
                | ClientError::Protocol(_),
            ))
            | Err(_) => Ok(None),
            Ok(Err(error)) => Err(error),
        }
    }
}

fn reap(mut child: Child) {
    std::thread::spawn(move || child.wait());
}
