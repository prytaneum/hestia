use chrono::Utc;
use serde::Serialize;
use strum::IntoEnumIterator;
use ts_rs::TS;
use uuid::Uuid;

use super::SyncKind;
use super::entry::Entry;
use super::options;
use super::store::Store;
use crate::content::Content;
use crate::instance::{InstanceError, Instances};

#[derive(Debug, Clone, Serialize, TS)]
pub struct SyncStatus {
    pub kind: SyncKind,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct InstanceSync {
    pub kind: SyncKind,
    pub included: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct SharedOption {
    pub key: String,
    pub value: String,
    pub synced: bool,
}

const RESOURCE_PACKS: &str = "resourcepacks";

impl Instances {
    pub async fn sync_status(&self) -> Result<Vec<SyncStatus>, InstanceError> {
        let store = Store::new(&self.db);
        let mut status = Vec::new();
        for kind in SyncKind::iter() {
            status.push(SyncStatus {
                kind,
                enabled: store.shared(kind).await?.is_some(),
            });
        }
        Ok(status)
    }

    pub async fn sync_sources(&self, kind: SyncKind) -> Result<Vec<Uuid>, InstanceError> {
        let mut sources = Vec::new();
        for instance in self.list().await? {
            let path = self
                .paths
                .instance(instance.id)
                .join(kind.format().map_or(RESOURCE_PACKS, |format| format.file()));
            if tokio::fs::try_exists(&path).await.unwrap_or(false) {
                sources.push(instance.id);
            }
        }
        Ok(sources)
    }

    #[tracing::instrument(skip(self, content))]
    pub async fn enable_sync(
        &self,
        kind: SyncKind,
        source: Option<Uuid>,
        content: &Content,
    ) -> Result<(), InstanceError> {
        let values = match (source, kind.format()) {
            (Some(id), Some(format)) => {
                let path = self.paths.instance(id).join(format.file());
                let file = tokio::fs::read(&path)
                    .await
                    .map_err(InstanceError::io(&path))?;
                format.read(&file).map_err(InstanceError::io(&path))?
            }
            (Some(id), None) => self.pack_values(id, content).await?,
            (None, _) => Vec::new(),
        };
        let _guard = self.syncing.lock().await;
        let changed_at = Utc::now();
        let shared: Vec<Entry> = values
            .into_iter()
            .map(|(key, value)| Entry {
                key,
                value,
                changed_at,
            })
            .collect();
        let store = Store::new(&self.db);
        store.disable(kind).await?;
        store.set_shared(kind, &shared).await?;
        tracing::info!(entries = shared.len(), "sync enabled");
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn disable_sync(&self, kind: SyncKind) -> Result<(), InstanceError> {
        let _guard = self.syncing.lock().await;
        Store::new(&self.db).disable(kind).await?;
        tracing::info!("sync disabled");
        Ok(())
    }

    pub async fn instance_sync(&self, id: Uuid) -> Result<Vec<InstanceSync>, InstanceError> {
        let store = Store::new(&self.db);
        let mut kinds = Vec::new();
        for status in self.sync_status().await? {
            if status.enabled {
                kinds.push(InstanceSync {
                    kind: status.kind,
                    included: !store.participation(id, status.kind).await?.excluded,
                });
            }
        }
        Ok(kinds)
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_instance_sync(
        &self,
        id: Uuid,
        kind: SyncKind,
        included: bool,
    ) -> Result<(), InstanceError> {
        let _guard = self.syncing.lock().await;
        self.get(id).await?;
        Store::new(&self.db).set_excluded(id, kind, !included).await
    }

    pub async fn shared_options(&self) -> Result<Vec<SharedOption>, InstanceError> {
        let store = Store::new(&self.db);
        let choices = store.option_choices().await?;
        Ok(store
            .shared(SyncKind::Options)
            .await?
            .unwrap_or_default()
            .into_iter()
            .map(|Entry { key, value, .. }| SharedOption {
                synced: choices
                    .get(&key)
                    .copied()
                    .unwrap_or_else(|| options::synced_by_default(&key)),
                key,
                value,
            })
            .collect())
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_shared_option(&self, key: &str, value: String) -> Result<(), InstanceError> {
        let _guard = self.syncing.lock().await;
        let store = Store::new(&self.db);
        let Some(mut shared) = store.shared(SyncKind::Options).await? else {
            return Ok(());
        };
        if let Some(entry) = shared.iter_mut().find(|entry| entry.key == key) {
            entry.value = value.replace(['\r', '\n'], "");
            entry.changed_at = Utc::now();
            store.set_shared(SyncKind::Options, &shared).await?;
        }
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_option_synced(&self, key: String, synced: bool) -> Result<(), InstanceError> {
        let _guard = self.syncing.lock().await;
        let store = Store::new(&self.db);
        let mut choices = store.option_choices().await?;
        choices.insert(key, synced);
        store.set_option_choices(&choices).await
    }
}
