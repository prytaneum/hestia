use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

use api::clients::PairedClient;
use api::pairing::Fingerprint;
use common::fs::write_private;

use crate::DaemonError;

const FILE: &str = "clients.json";

#[derive(Debug)]
pub struct PairedClients {
    path: PathBuf,
    clients: RwLock<Vec<PairedClient>>,
}

impl PairedClients {
    pub fn load(dir: &Path) -> Result<Self, DaemonError> {
        let path = dir.join(FILE);
        let clients = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|source| DaemonError::File {
                path: path.clone(),
                source,
            })?,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(DaemonError::io(path.display())(error)),
        };
        Ok(Self {
            path,
            clients: RwLock::new(clients),
        })
    }

    pub fn contains(&self, fingerprint: &Fingerprint) -> bool {
        self.clients
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|client| client.fingerprint == *fingerprint)
    }

    pub fn list(&self) -> Vec<PairedClient> {
        self.clients
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn add(&self, client: PairedClient) -> Result<(), DaemonError> {
        self.update(|clients| {
            clients.push(client);
            Some(())
        })
        .map(drop)
    }

    pub fn remove(&self, id: &str) -> Result<Option<PairedClient>, DaemonError> {
        self.update(|clients| {
            let index = clients.iter().position(|client| client.id == id)?;
            Some(clients.remove(index))
        })
    }

    fn update<T>(
        &self,
        change: impl FnOnce(&mut Vec<PairedClient>) -> Option<T>,
    ) -> Result<Option<T>, DaemonError> {
        let mut clients = self.clients.write().unwrap_or_else(PoisonError::into_inner);
        let mut next = clients.clone();
        let Some(changed) = change(&mut next) else {
            return Ok(None);
        };
        let bytes = serde_json::to_vec_pretty(&next)?;
        write_private(&self.path, &bytes).map_err(DaemonError::io(self.path.display()))?;
        *clients = next;
        Ok(Some(changed))
    }
}
