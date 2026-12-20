use std::io::ErrorKind;
use std::path::Path;

use chrono::{DateTime, Utc};
use strum::IntoEnumIterator;
use uuid::Uuid;

use super::SyncKind;
use super::entry::Entry;
use super::format::Format;
use super::merge::Merge;
use super::options;
use super::store::Store;
use crate::core::fs;
use crate::game::data_version;
use crate::instance::{InstanceError, Instances};

const BACKUP: &str = ".hestia-backup";

impl Instances {
    #[tracing::instrument(level = "debug", skip(self, client_jar))]
    pub async fn sync(&self, id: Uuid, client_jar: Option<&Path>) -> Vec<SyncKind> {
        let _guard = self.syncing.lock().await;
        if self.running(id).await.is_some() {
            return Vec::new();
        }
        let mut skipped = Vec::new();
        for kind in SyncKind::iter() {
            let Some(format) = kind.format() else {
                continue;
            };
            if let Err(error) = self.sync_file(id, kind, format, client_jar).await {
                tracing::warn!(%id, %kind, %error, "sync skipped");
                skipped.push(kind);
            }
        }
        skipped
    }

    pub async fn sync_idle(&self) {
        match self.list().await {
            Ok(instances) => {
                for instance in instances {
                    self.sync(instance.id, None).await;
                }
            }
            Err(error) => tracing::warn!(%error, "failed to list instances to sync"),
        }
    }

    async fn sync_file(
        &self,
        id: Uuid,
        kind: SyncKind,
        format: &dyn Format,
        client_jar: Option<&Path>,
    ) -> Result<(), InstanceError> {
        let store = Store::new(&self.db);
        let Some(shared) = store.shared(kind).await? else {
            return Ok(());
        };
        let participation = store.participation(id, kind).await?;
        if participation.excluded {
            return Ok(());
        }

        let dir = self.paths.instance(id);
        let path = dir.join(format.file());
        let found = read(&path).await.map_err(InstanceError::io(&path))?;
        let agreed = participation.agreed.filter(|_| found.is_some());
        let exists = found.is_some();
        let (file, edited_at) = match (found, client_jar) {
            (Some(found), _) => found,
            (None, Some(jar)) => (format.blank(data_version(jar).await), Utc::now()),
            (None, None) => return Ok(()),
        };

        let choices = match kind {
            SyncKind::Options => store.option_choices().await?,
            _ => Default::default(),
        };
        let covered = |key: &str| {
            let chosen = kind != SyncKind::Options
                || choices
                    .get(key)
                    .copied()
                    .unwrap_or_else(|| options::synced_by_default(key));
            chosen && format.covers(&file, key)
        };
        let invalid = |error| InstanceError::io(&path)(error);
        let (shared, untouched): (Vec<Entry>, Vec<Entry>) =
            shared.into_iter().partition(|entry| covered(&entry.key));
        let mut local = format.read(&file).map_err(invalid)?;
        local.retain(|(key, _)| covered(key));

        let mut merged = Merge {
            agreed: agreed.as_ref(),
            shared,
            local,
            edited_at,
            removable: format.removable(),
        }
        .settle();
        if let Some(limit) = format.limit() {
            merged.limit(limit);
        }

        let written = format.write(&file, &merged.local).map_err(invalid)?;
        if written != file {
            if exists && agreed.is_none() {
                let backup = dir.join(BACKUP).join(format.file());
                fs::write_atomic(&backup, &file)
                    .await
                    .map_err(InstanceError::io(&backup))?;
            }
            fs::write_atomic(&path, &written)
                .await
                .map_err(InstanceError::io(&path))?;
            tracing::debug!(%kind, "shared values written");
        }
        merged.shared.extend(untouched);
        store.settle(id, kind, &merged.shared, &merged.agreed).await
    }
}

async fn read(path: &Path) -> std::io::Result<Option<(Vec<u8>, DateTime<Utc>)>> {
    let file = match tokio::fs::read(path).await {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let modified = tokio::fs::metadata(path).await?.modified()?;
    Ok(Some((file, modified.into())))
}
