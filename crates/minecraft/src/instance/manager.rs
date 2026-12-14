use chrono::Utc;
use common::download::{Downloader, Progress};
use common::http::Client;
use db::{Database, Repository};
use uuid::Uuid;

use super::install::{InstalledVersion, Installer, map_to_resources};
use super::launch::{self, GameProcess, Prepare, Redactor, Runner};
use super::loader::{LoaderContext, Loaders, ResolvedVersion, merge};
use super::meta::Versions;
use super::{
    GameVersion, Instance, InstanceError, InstancePaths, InstanceUpdate, LaunchOptions, LoaderKind,
    LoaderVersion, NewInstance, RunningMarker, Stage, settings, store,
};
use crate::auth::Auth;
use crate::cache::Cache;
use crate::fs;
use crate::host::Host;
use crate::java::Java;

pub struct Instances {
    db: Database,
    paths: InstancePaths,
    host: Option<Host>,
    versions: Versions,
    loaders: Loaders,
    installer: Installer,
}

struct Prepared {
    instance: Instance,
    resolved: ResolvedVersion,
    selected: launch::SelectedJava,
    installed: InstalledVersion,
    host: Host,
}

impl Instances {
    pub fn new(db: Database, http: Client, downloader: Downloader, paths: InstancePaths) -> Self {
        let cache = Cache::new(paths.cache.clone(), http.clone());
        let loaders = Loaders::new(LoaderContext {
            cache: cache.join("loaders"),
            http,
            downloader: downloader.clone(),
            dir: paths.libraries.clone(),
        });
        tracing::info!(root = %paths.instances.display(), "instance manager ready");
        Self {
            versions: Versions::new(cache.join("mojang")),
            loaders,
            installer: Installer::new(paths.clone(), downloader),
            host: Host::current(),
            db,
            paths,
        }
    }

    pub async fn game_versions(&self) -> Result<Vec<GameVersion>, InstanceError> {
        self.versions.list().await
    }

    pub fn loaders(&self) -> Vec<LoaderKind> {
        self.loaders.kinds()
    }

    pub async fn loader_versions(
        &self,
        loader: LoaderKind,
        game: &str,
    ) -> Result<Vec<LoaderVersion>, InstanceError> {
        self.loaders.versions(loader, game).await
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
    pub async fn create(&self, new: NewInstance) -> Result<Instance, InstanceError> {
        let name = validate_name(&new.name)?;
        let loader_version = self
            .validate(&new.game_version, new.loader, new.loader_version)
            .await?;
        let instance = Instance {
            id: Uuid::new_v4(),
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
        };
        let dir = self.paths.instance(instance.id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(InstanceError::io(&dir))?;
        self.db
            .instances()
            .insert(&store::to_row(&instance)?)
            .await?;
        tracing::info!(id = %instance.id, "instance created");
        Ok(instance)
    }

    #[tracing::instrument(skip(self, update))]
    pub async fn update(
        &self,
        id: Uuid,
        update: InstanceUpdate,
    ) -> Result<Instance, InstanceError> {
        let current = self.get(id).await?;
        let name = validate_name(&update.name)?;
        let loader_version = self
            .validate(&update.game_version, update.loader, update.loader_version)
            .await?;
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
        tracing::info!("instance removed");
        Ok(())
    }

    #[tracing::instrument(skip(self, java, on_stage))]
    pub async fn install(
        &self,
        id: Uuid,
        java: &Java,
        force: bool,
        on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        self.prepare(id, java, force, on_stage).await?;
        Ok(())
    }

    #[tracing::instrument(skip(self, java, auth, runner, on_stage))]
    pub async fn launch(
        &self,
        id: Uuid,
        java: &Java,
        auth: &Auth,
        options: LaunchOptions,
        runner: &dyn Runner,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<GameProcess, InstanceError> {
        if self.running(id).await.is_some() {
            return Err(InstanceError::Running(id));
        }
        let Prepared {
            instance,
            resolved,
            selected,
            installed,
            host,
        } = self.prepare(id, java, false, &mut on_stage).await?;

        let game_dir = self.paths.instance(id);
        tokio::fs::create_dir_all(&game_dir)
            .await
            .map_err(InstanceError::io(&game_dir))?;
        if installed.index.map_to_resources {
            map_to_resources(&self.paths, &installed.index, &game_dir).await?;
        }

        let account = launch::credentials(auth, options.account).await?;
        on_stage(Stage::Starting);
        let defaults = settings::defaults(&self.db).await?;
        let spec = launch::prepare(&Prepare {
            paths: &self.paths,
            resolved: &resolved,
            installed: &installed,
            runtime: &selected.runtime,
            instance: &instance,
            defaults: &defaults,
            credentials: &account.credentials,
            os: host.os,
        })?;
        tracing::debug!(?spec, "launch spec prepared");

        let memory_max = spec.memory_max;
        let session = runner.session(account.credentials);
        let redactor = Redactor::new(session.secrets());
        let child = runner.spawn(spec, session)?;
        if let Some(pid) = child.pid() {
            RunningMarker::new(pid, memory_max)
                .await
                .write(&game_dir)
                .await?;
        }
        self.db.instances().set_last_played(id, Utc::now()).await?;
        Ok(GameProcess::new(
            child,
            redactor,
            game_dir,
            account.offline,
            memory_max,
            selected.warnings,
        ))
    }

    pub async fn running(&self, id: Uuid) -> Option<RunningMarker> {
        let dir = self.paths.instance(id);
        let marker = RunningMarker::read(&dir).await?;
        if marker.alive().await {
            Some(marker)
        } else {
            tracing::info!(%id, pid = marker.pid, "removing stale running marker");
            RunningMarker::remove(&dir).await;
            None
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn kill(&self, id: Uuid) -> bool {
        match self.running(id).await {
            Some(marker) => marker.kill().await,
            None => false,
        }
    }

    pub fn dir(&self, id: Uuid) -> std::path::PathBuf {
        self.paths.instance(id)
    }

    async fn prepare(
        &self,
        id: Uuid,
        java: &Java,
        force: bool,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<Prepared, InstanceError> {
        on_stage(Stage::Resolving);
        let host = self.host.ok_or(InstanceError::UnsupportedPlatform)?;
        let instance = self.get(id).await?;
        let resolved = self.resolve(&instance).await?;
        let selected = launch::select_java(java, &instance, &resolved.info, host, |progress| {
            on_stage(Stage::Java {
                done: progress.done_bytes,
                total: progress.total_bytes,
            });
        })
        .await?;
        let installed = self
            .installer
            .install(
                &resolved,
                host.os,
                selected.runtime.arch,
                force,
                |progress: Progress| {
                    on_stage(Stage::Downloading {
                        done: progress.done_bytes,
                        total: progress.total_bytes,
                    });
                },
            )
            .await?;
        Ok(Prepared {
            instance,
            resolved,
            selected,
            installed,
            host,
        })
    }

    #[tracing::instrument(skip_all, fields(game = %instance.game_version, loader = %instance.loader))]
    async fn resolve(&self, instance: &Instance) -> Result<ResolvedVersion, InstanceError> {
        let entry = self.versions.find(&instance.game_version).await?;
        let mut info = self.versions.info(&entry).await?;
        let loader_version = instance.loader_version.as_deref();
        if let Some(patch) = self
            .loaders
            .patch(
                instance.loader,
                &instance.game_version,
                loader_version.unwrap_or_default(),
            )
            .await?
        {
            info = merge(info, patch);
        }
        let id =
            ResolvedVersion::compose_id(&instance.game_version, instance.loader, loader_version);
        if !fs::is_single(&id) {
            return Err(InstanceError::UnsafePath(id));
        }
        info.id.clone_from(&id);
        self.write_resolved(&id, &info).await?;
        Ok(ResolvedVersion {
            id,
            game: instance.game_version.clone(),
            info,
        })
    }

    async fn write_resolved(
        &self,
        id: &str,
        info: &super::meta::VersionInfo,
    ) -> Result<(), InstanceError> {
        let path = self.paths.version_file(id, "json");
        let dir = self.paths.version_dir(id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(InstanceError::io(&dir))?;
        let bytes = serde_json::to_vec_pretty(info)
            .map_err(|error| InstanceError::Internal(error.to_string()))?;
        let staged = dir.join(format!(".{id}.{}.tmp", Uuid::new_v4()));
        tokio::fs::write(&staged, bytes)
            .await
            .map_err(InstanceError::io(&staged))?;
        tokio::fs::rename(&staged, &path)
            .await
            .map_err(InstanceError::io(&path))
    }

    async fn validate(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<String>,
    ) -> Result<Option<String>, InstanceError> {
        self.versions.find(game).await?;
        let loader_version = match loader {
            LoaderKind::Vanilla => {
                self.loaders.versions(loader, game).await?;
                None
            }
            _ => {
                let version =
                    loader_version.ok_or_else(|| InstanceError::LoaderVersionNotFound {
                        loader,
                        version: String::new(),
                        game: game.to_owned(),
                    })?;
                let available = self.loaders.versions(loader, game).await?;
                if !available.iter().any(|candidate| candidate.id == version) {
                    return Err(InstanceError::LoaderVersionNotFound {
                        loader,
                        version,
                        game: game.to_owned(),
                    });
                }
                Some(version)
            }
        };
        let id = ResolvedVersion::compose_id(game, loader, loader_version.as_deref());
        if !fs::is_single(&id) {
            return Err(InstanceError::VersionNotFound(id));
        }
        Ok(loader_version)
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
