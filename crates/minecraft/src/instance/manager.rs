use chrono::Utc;
use db::{Database, Repository};
use tokio::sync::{Mutex, Semaphore};
use uuid::Uuid;

use super::{
    Exporters, Importers, Instance, InstanceError, InstancePaths, InstanceUpdate, NewInstance,
    SyncKind, store,
};
use crate::core::fs;
use crate::core::host::Host;
use crate::loader::Loaders;

const CONCURRENT_DECODES: usize = 4;

pub struct Instances {
    pub(super) db: Database,
    pub(super) paths: InstancePaths,
    pub(super) host: Option<Host>,
    pub(super) importers: Importers,
    pub(super) exporters: Exporters,
    pub(super) decoding: Semaphore,
    pub(super) syncing: Mutex<()>,
    pub(super) syncing_packs: Mutex<()>,
}

impl Instances {
    pub fn new(db: Database, paths: InstancePaths) -> Self {
        tracing::info!(root = %paths.instances.display(), "instance manager ready");
        Self {
            db,
            paths,
            host: Host::current(),
            importers: Importers::default(),
            exporters: Exporters::default(),
            decoding: Semaphore::new(CONCURRENT_DECODES),
            syncing: Mutex::new(()),
            syncing_packs: Mutex::new(()),
        }
    }

    pub async fn list(&self) -> Result<Vec<Instance>, InstanceError> {
        self.db
            .instances()
            .all()
            .await?
            .into_iter()
            .map(store::from_row)
            .collect()
    }

    pub async fn get(&self, id: Uuid) -> Result<Instance, InstanceError> {
        let row = self
            .db
            .instances()
            .get(&id)
            .await?
            .ok_or(InstanceError::NotFound(id))?;
        store::from_row(row)
    }

    #[tracing::instrument(skip_all, fields(game = %new.game_version, loader = %new.loader))]
    pub async fn create(
        &self,
        loaders: &Loaders,
        new: NewInstance,
    ) -> Result<Instance, InstanceError> {
        let name = validate_name(&new.name)?;
        let loader_version = loaders
            .validate(&new.game_version, new.loader, new.loader_version)
            .await?;
        let id = Uuid::new_v4();
        let dir = self.paths.instance(id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(InstanceError::io(&dir))?;
        let icon = match new.icon {
            Some(choice) => Some(self.store_icon(id, choice).await?),
            None => None,
        };
        let instance = Instance {
            id,
            name,
            game_version: new.game_version,
            loader: new.loader,
            loader_version,
            java_runtime: None,
            memory_max: None,
            jvm_args: None,
            resolution: None,
            created_at: Utc::now(),
            last_played_at: None,
            icon,
        };
        self.db
            .instances()
            .insert(&store::to_row(&instance)?)
            .await?;
        tracing::info!(id = %instance.id, "instance created");
        Ok(instance)
    }

    #[tracing::instrument(skip(self, loaders, update))]
    pub async fn update(
        &self,
        loaders: &Loaders,
        id: Uuid,
        update: InstanceUpdate,
    ) -> Result<Instance, InstanceError> {
        let current = self.get(id).await?;
        let name = validate_name(&update.name)?;
        let unchanged = update.game_version == current.game_version
            && update.loader == current.loader
            && update.loader_version == current.loader_version;
        let loader_version = if unchanged {
            update.loader_version
        } else {
            loaders
                .validate(&update.game_version, update.loader, update.loader_version)
                .await?
        };
        let instance = Instance {
            name,
            game_version: update.game_version,
            loader: update.loader,
            loader_version,
            java_runtime: update.java_runtime,
            memory_max: update.memory_max,
            jvm_args: update.jvm_args,
            resolution: update.resolution,
            ..current
        };
        self.db
            .instances()
            .update(&store::to_row(&instance)?)
            .await?;
        if !unchanged {
            self.db
                .instance_sync()
                .forget(id, Some(SyncKind::ResourcePacks.into()))
                .await?;
        }
        tracing::info!("instance updated");
        Ok(instance)
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove(&self, id: Uuid) -> Result<(), InstanceError> {
        self.get(id).await?;
        if self.running(id).await.is_some() {
            return Err(InstanceError::Running(id));
        }
        let dir = self.paths.instance(id);
        if tokio::fs::try_exists(&dir).await.unwrap_or(false) {
            let trash = self.paths.staging_dir("removed", &id.to_string());
            fs::retire(&dir, &trash)
                .await
                .map_err(InstanceError::io(&dir))?;
        }
        self.db.instances().delete(&id).await?;
        fs::discard(&self.paths.instance_thumbnails(id)).await;
        tracing::info!("instance removed");
        Ok(())
    }

    pub fn dir(&self, id: Uuid) -> std::path::PathBuf {
        self.paths.instance(id)
    }
}

fn validate_name(name: &str) -> Result<String, InstanceError> {
    let name = name.trim();
    if name.is_empty() {
        Err(InstanceError::InvalidName)
    } else {
        Ok(name.to_owned())
    }
}
