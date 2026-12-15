use chrono::Utc;
use db::{Database, Repository};
use uuid::Uuid;

use super::{
    Instance, InstanceError, InstancePaths, InstanceUpdate, LaunchOptions, Launched, Launcher,
    NewInstance, Stage, Toolkit, settings, store,
};
use crate::core::fs;
use crate::core::host::Host;
use crate::game::{
    Game, InstallProgress, InstallTarget, InstalledVersion, ResolvedVersion, map_to_resources,
};
use crate::launch::client::{self, Prepare};
use crate::launch::{GameProcess, RunningMarker};

pub struct Instances {
    db: Database,
    paths: InstancePaths,
    host: Option<Host>,
}

struct Prepared {
    instance: Instance,
    resolved: ResolvedVersion,
    selected: client::SelectedJava,
    installed: InstalledVersion,
    host: Host,
}

impl Instances {
    pub fn new(db: Database, paths: InstancePaths) -> Self {
        tracing::info!(root = %paths.instances.display(), "instance manager ready");
        Self {
            db,
            paths,
            host: Host::current(),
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
    pub async fn create(&self, game: &Game, new: NewInstance) -> Result<Instance, InstanceError> {
        let name = validate_name(&new.name)?;
        let loader_version = game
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

    #[tracing::instrument(skip(self, game, update))]
    pub async fn update(
        &self,
        game: &Game,
        id: Uuid,
        update: InstanceUpdate,
    ) -> Result<Instance, InstanceError> {
        let current = self.get(id).await?;
        let name = validate_name(&update.name)?;
        let loader_version = game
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

    #[tracing::instrument(skip(self, toolkit, on_stage))]
    pub async fn install(
        &self,
        id: Uuid,
        toolkit: Toolkit<'_>,
        force: bool,
        on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        self.prepare(id, toolkit, force, on_stage).await?;
        Ok(())
    }

    #[tracing::instrument(skip(self, launcher, on_stage))]
    pub async fn launch(
        &self,
        id: Uuid,
        launcher: &Launcher<'_>,
        options: LaunchOptions,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<Launched, InstanceError> {
        let Launcher { toolkit, auth } = *launcher;
        let Toolkit { game, runner, .. } = toolkit;
        if self.running(id).await.is_some() {
            return Err(InstanceError::Running(id));
        }
        let Prepared {
            instance,
            resolved,
            selected,
            installed,
            host,
        } = self.prepare(id, toolkit, false, &mut on_stage).await?;

        let game_dir = self.paths.instance(id);
        tokio::fs::create_dir_all(&game_dir)
            .await
            .map_err(InstanceError::io(&game_dir))?;
        if installed.index.map_to_resources {
            map_to_resources(game.paths(), &installed.index, &game_dir).await?;
        }

        let account = client::credentials(auth, options.account).await?;
        on_stage(Stage::Starting);
        let defaults = settings::defaults(&self.db).await?;
        let spec = client::prepare(&Prepare {
            paths: game.paths(),
            game_dir: &game_dir,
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
        let java_path = spec.java.clone();
        let secrets = account.credentials.secrets();
        let child = runner
            .spawn(spec, &secrets)
            .map_err(InstanceError::io(&java_path))?;
        if let Some(pid) = child.pid() {
            RunningMarker::new(pid, memory_max)
                .await
                .write(&game_dir)
                .await
                .map_err(InstanceError::io(&game_dir))?;
        }
        self.db.instances().set_last_played(id, Utc::now()).await?;
        Ok(Launched {
            process: GameProcess::new(child, secrets, game_dir, memory_max),
            offline: account.offline,
            warnings: selected.warnings,
        })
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
        toolkit: Toolkit<'_>,
        force: bool,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<Prepared, InstanceError> {
        let Toolkit { game, java, runner } = toolkit;
        on_stage(Stage::Resolving);
        let host = self.host.ok_or(InstanceError::UnsupportedPlatform)?;
        let instance = self.get(id).await?;
        let resolved = game
            .resolve(
                &instance.game_version,
                instance.loader,
                instance.loader_version.as_deref(),
            )
            .await?;
        let selected = client::select_java(java, &instance, &resolved.info, host, |progress| {
            on_stage(Stage::Java {
                done: progress.done_bytes,
                total: progress.total_bytes,
            });
        })
        .await?;
        let target = InstallTarget {
            os: host.os,
            runtime: &selected.runtime,
            runner,
        };
        let installed = game
            .install(&resolved, &target, force, |progress| {
                on_stage(match progress {
                    InstallProgress::Download(progress) => Stage::Downloading {
                        done: progress.done_bytes,
                        total: progress.total_bytes,
                    },
                    InstallProgress::Process { done, total } => Stage::Processing { done, total },
                });
            })
            .await?;
        Ok(Prepared {
            instance,
            resolved,
            selected,
            installed,
            host,
        })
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
