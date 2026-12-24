use chrono::Utc;
use db::Repository;
use uuid::Uuid;

use super::manager::validate_name;
use super::progress::Counter;
use super::{Instance, InstanceError, InstanceIcon, Instances, Stage, store};
use crate::core::fs;

impl Instances {
    #[tracing::instrument(skip(self))]
    pub async fn duplicate(&self, id: Uuid, name: &str) -> Result<Instance, InstanceError> {
        let source = self.get(id).await?;
        let mut copy = Instance {
            id: Uuid::new_v4(),
            name: validate_name(name)?,
            created_at: Utc::now(),
            last_played_at: None,
            ..source
        };
        let dir = self.paths.instance(copy.id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(InstanceError::io(&dir))?;
        if let Some(InstanceIcon::Image { key }) = copy.icon {
            let (from, to) = (self.paths.icon(id, key), self.paths.icon(copy.id, key));
            if let Err(error) = tokio::fs::copy(&from, &to).await {
                tracing::warn!(%error, "duplicated without its icon");
                copy.icon = None;
            }
        }
        self.db.instances().insert(&store::to_row(&copy)?).await?;
        tracing::info!(id = %copy.id, "instance duplicated");
        Ok(copy)
    }

    #[tracing::instrument(skip(self, on_stage))]
    pub async fn copy_files(
        &self,
        source: Uuid,
        id: Uuid,
        on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        let staged = self.paths.staging_dir("copy", &id.to_string());
        let copied = self.fill(source, id, &staged, on_stage).await;
        if copied.is_err() {
            fs::discard(&staged).await;
        }
        copied?;
        self.db.instance_sync().copy(source, id).await?;
        self.db.content_sources().copy(source, id).await?;
        if let Some(mut pack) = self.db.instance_packs().get(&source).await? {
            pack.instance_id = id;
            self.db.instance_packs().upsert(&pack).await?;
        }
        tracing::info!("instance files copied");
        Ok(())
    }

    async fn fill(
        &self,
        source: Uuid,
        id: Uuid,
        staged: &std::path::Path,
        on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        let origin = self.paths.instance(source);
        let counter = Counter::default();
        let (progress, from, into) = (counter.clone(), origin.clone(), staged.to_path_buf());
        let task = tokio::task::spawn_blocking(move || progress.copy(&from, &[], &into));
        counter
            .watch(task, |done, total| Stage::Copying { done, total }, on_stage)
            .await
            .map_err(InstanceError::io(&origin))?;
        let target = self.paths.instance(id);
        if let Some(InstanceIcon::Image { key }) = self.get(id).await?.icon {
            let icon = self.paths.icon(id, key);
            if let Some(name) = icon.file_name() {
                tokio::fs::copy(&icon, staged.join(name))
                    .await
                    .map_err(InstanceError::io(&icon))?;
            }
        }
        let trash = self.paths.staging_dir("copied", &id.to_string());
        fs::commit(staged, &target, &trash)
            .await
            .map_err(InstanceError::io(&target))
    }
}
