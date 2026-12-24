use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use ts_rs::TS;

use api::pairing::JoinToken;
use api::protocol::Endpoint;
use api::system::Version;
use client::{Client, ClientError, Context, ContextStore, DEFAULT_CONTEXT, LocalDaemon, hostname};
use common::error::ErrorPayload;
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter};
use tokio::sync::watch;

use super::events;
use super::session::Session;

const REMOTE_EVENT: &str = "daemon:remote";
const TCP_SCHEME: &str = "tcp://";

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Remote {
    pub name: String,
    pub local: bool,
    pub shares_home: bool,
    pub endpoint: String,
    #[serde(flatten)]
    pub link: Link,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(rename = "RemoteLink")]
pub enum Link {
    Connecting,
    Connected { version: Version },
    Unreachable { error: ErrorPayload },
}

pub struct Remotes {
    store: ContextStore,
    local: LocalDaemon,
    peers: Mutex<BTreeMap<String, Peer>>,
}

struct Peer {
    context: Context,
    client: Arc<Client>,
    link: Link,
    retry: watch::Sender<()>,
    online: watch::Sender<()>,
    follower: JoinHandle<()>,
}

impl Peer {
    fn remote(&self, name: &str) -> Remote {
        let local = name == DEFAULT_CONTEXT;
        Remote {
            name: name.to_owned(),
            local,
            shares_home: local && Endpoint::system().as_ref() != Some(&self.context.endpoint),
            endpoint: self.context.endpoint.to_string(),
            link: self.link.clone(),
        }
    }
}

impl Remotes {
    pub fn new(store: ContextStore, local: LocalDaemon) -> Self {
        Self {
            store,
            local,
            peers: Mutex::default(),
        }
    }

    pub fn list(&self, app: &AppHandle) -> Result<Vec<Remote>, ClientError> {
        self.sync(app)?;
        let peers = self.peers();
        let (local, paired): (Vec<_>, Vec<_>) = peers
            .iter()
            .map(|(name, peer)| peer.remote(name))
            .partition(|remote| remote.local);
        Ok(local.into_iter().chain(paired).collect())
    }

    pub fn client(&self, name: &str) -> Result<Arc<Client>, ClientError> {
        self.peers()
            .get(name)
            .map(|peer| peer.client.clone())
            .ok_or_else(|| ClientError::UnknownContext(name.to_owned()))
    }

    pub fn session(&self, name: &str) -> Result<Session, ClientError> {
        self.peers()
            .get(name)
            .map(|peer| Session::new(peer.client.clone(), peer.online.subscribe()))
            .ok_or_else(|| ClientError::UnknownContext(name.to_owned()))
    }

    pub async fn connect(
        &self,
        app: &AppHandle,
        name: String,
        address: &str,
        token: &str,
    ) -> Result<(), ClientError> {
        if self.store.contains(&name)? {
            return Err(ClientError::ContextExists(name));
        }
        let address = address.trim();
        let endpoint: Endpoint = if address.contains("://") {
            address.parse()
        } else {
            format!("{TCP_SCHEME}{address}").parse()
        }
        .map_err(ClientError::InvalidEndpoint)?;
        let token: JoinToken = token.parse().map_err(ClientError::InvalidToken)?;
        let credentials = Client::join(endpoint.clone(), &token, &hostname()).await?;
        self.store.add(&Context {
            name,
            endpoint,
            credentials: Some(credentials),
        })?;
        tracing::info!("remote connected");
        self.sync(app)
    }

    pub fn disconnect(&self, name: &str) -> Result<(), ClientError> {
        self.store.remove(name)?;
        if let Some(peer) = self.peers().remove(name) {
            peer.follower.abort();
        }
        tracing::info!("remote disconnected");
        Ok(())
    }

    pub fn retry(&self, app: &AppHandle, name: &str) {
        let unreachable = self
            .peers()
            .get(name)
            .is_some_and(|peer| matches!(peer.link, Link::Unreachable { .. }));
        if unreachable {
            self.set_link(app, name, Link::Connecting);
        }
        if let Some(peer) = self.peers().get(name) {
            peer.retry.send_replace(());
        }
    }

    pub(super) fn set_link(&self, app: &AppHandle, name: &str, link: Link) {
        let remote = {
            let mut peers = self.peers();
            let Some(peer) = peers.get_mut(name).filter(|peer| peer.link != link) else {
                return;
            };
            peer.link = link;
            if matches!(peer.link, Link::Connected { .. }) {
                peer.online.send_replace(());
            }
            peer.remote(name)
        };
        match &remote.link {
            Link::Connecting => {}
            Link::Connected { version } => {
                tracing::info!(remote = name, version = %version.version, "daemon connected");
            }
            Link::Unreachable { error } if remote.local => {
                tracing::debug!(remote = name, code = %error.code, "local daemon unreachable");
            }
            Link::Unreachable { error } => {
                tracing::warn!(remote = name, code = %error.code, "daemon unreachable");
            }
        }
        let _ = app.emit(REMOTE_EVENT, remote);
    }

    pub(super) fn sync(&self, app: &AppHandle) -> Result<(), ClientError> {
        let names = self.store.names()?;
        let mut peers = self.peers();
        peers.retain(|name, peer| {
            let known = names.contains(name);
            if !known {
                peer.follower.abort();
            }
            known
        });
        for name in names {
            if let Err(error) = self.follow(app, &mut peers, &name) {
                tracing::warn!(remote = name, %error, "skipped an unusable remote");
            }
        }
        Ok(())
    }

    fn follow(
        &self,
        app: &AppHandle,
        peers: &mut BTreeMap<String, Peer>,
        name: &str,
    ) -> Result<(), ClientError> {
        let context = if name == DEFAULT_CONTEXT {
            self.local.context()?
        } else {
            self.store.get(name)?
        };
        if peers.get(name).is_some_and(|peer| peer.context == context) {
            return Ok(());
        }
        let client = Arc::new(Client::new(&context)?);
        let retry = watch::Sender::new(());
        let session = Session::new(client.clone(), retry.subscribe());
        let follower =
            tauri::async_runtime::spawn(events::follow(app.clone(), name.to_owned(), session));
        let replaced = peers.insert(
            name.to_owned(),
            Peer {
                context,
                client,
                link: Link::Connecting,
                retry,
                online: watch::Sender::new(()),
                follower,
            },
        );
        if let Some(peer) = replaced {
            peer.follower.abort();
        }
        Ok(())
    }

    fn peers(&self) -> MutexGuard<'_, BTreeMap<String, Peer>> {
        self.peers.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
