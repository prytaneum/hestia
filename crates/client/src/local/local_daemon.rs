use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};

use api::system::{GetVersion, Shutdown, ShutdownOptions, Version};

use super::launch::{self, Launch};
use super::{LocalBinary, LocalStatus, autostart, binary};
use crate::{Client, ClientError, Context, ContextStore};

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

    pub fn is_installed(&self) -> bool {
        self.binary().is_ok_and(|binary| binary.is_some())
    }

    pub fn binary(&self) -> Result<Option<LocalBinary>, ClientError> {
        binary::locate(&self.store)
    }

    pub async fn set_binary(&self, path: Option<&Path>) -> Result<(), ClientError> {
        let custom = match path {
            Some(path) => Some(binary::verify(path).await?),
            None => None,
        };
        if let Some(current) = self.binary()? {
            let next = custom.clone().or_else(binary::detect);
            autostart::transfer(&current.path, next.as_deref())?;
        }
        self.store.set_daemon_binary(custom)
    }

    pub async fn status(&self) -> Result<LocalStatus, ClientError> {
        if let Some(version) = self.version().await? {
            return Ok(LocalStatus::Running { version });
        }
        Ok(match self.binary()? {
            Some(_) => LocalStatus::Stopped,
            None => LocalStatus::NotInstalled,
        })
    }

    pub async fn start(&self) -> Result<LocalStatus, ClientError> {
        if let Some(version) = self.version().await? {
            return Ok(LocalStatus::Running { version });
        }
        let binary = self.executable()?;
        let home = self.store.home()?;
        let mut child = match launch::launch(&binary, home.root())
            .map_err(ClientError::io(binary.display()))?
        {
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
        self.executable()?;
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

    pub fn autostart(&self) -> Result<bool, ClientError> {
        match self.binary()? {
            Some(binary) => autostart::enabled(&binary.path),
            None => Ok(false),
        }
    }

    pub fn set_autostart(&self, on: bool) -> Result<(), ClientError> {
        let binary = if on {
            self.executable()?
        } else {
            self.binary()?.ok_or(ClientError::DaemonNotInstalled)?.path
        };
        autostart::set(&binary, on)
    }

    pub fn context(&self) -> Result<Context, ClientError> {
        self.store.local()
    }

    fn executable(&self) -> Result<PathBuf, ClientError> {
        let binary = self.binary()?.ok_or(ClientError::DaemonNotInstalled)?;
        if binary.missing {
            return Err(ClientError::DaemonBinaryMissing(binary.path));
        }
        Ok(binary.path)
    }

    fn client(&self) -> Result<Client, ClientError> {
        Client::new(&self.context()?)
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
