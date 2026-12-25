use chrono::Utc;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::java::{self, SelectedJava};
use super::settings::{self, LaunchDefaults};
use super::{Instance, InstanceError, Instances, SyncKind, account, quick_play};
use crate::auth::Auth;
use crate::content::Content;
use crate::core::host::Host;
use crate::game::{InstalledVersion, ResolvedVersion, Side};
use crate::install::{InstallProgress, InstallTarget, Installer, map_to_resources};
use crate::java::Java;
use crate::launch::client::{self, LaunchSettings, Prepare, QuickPlay};
use crate::loader::Loaders;
use crate::multiplayer::ServerAddress;
use crate::process::{GameProcess, Runner, RunningMarker};

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct LaunchOptions {
    #[serde(default)]
    pub account: Option<Uuid>,
    #[serde(default)]
    pub quick_play: Option<QuickPlay>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Stage {
    Resolving,
    Java { done: u64, total: u64 },
    Downloading { done: u64, total: u64 },
    Processing { done: u64, total: u64 },
    Copying { done: u64, total: u64 },
    Exporting { done: u64, total: u64 },
    Starting,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LaunchWarning {
    JavaMismatch { expected: u32, found: u32 },
    SyncSkipped { sync: SyncKind },
}

pub struct Launched {
    pub process: GameProcess,
    pub offline: bool,
    pub detectable: bool,
    pub warnings: Vec<LaunchWarning>,
}

#[derive(Clone, Copy)]
pub struct Toolkit<'a> {
    pub loaders: &'a Loaders,
    pub installer: &'a Installer,
    pub java: &'a Java,
    pub runner: &'a dyn Runner,
}

pub struct Launcher<'a> {
    pub toolkit: Toolkit<'a>,
    pub auth: &'a Auth,
    pub content: &'a Content,
    pub detectable: bool,
}

struct Prepared {
    instance: Instance,
    resolved: ResolvedVersion,
    selected: SelectedJava,
    installed: InstalledVersion,
    host: Host,
}

impl Instances {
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
        let Launcher {
            toolkit,
            auth,
            content,
            detectable,
        } = *launcher;
        let Toolkit {
            installer, runner, ..
        } = toolkit;
        if self.running(id).await.is_some() {
            return Err(InstanceError::Running(id));
        }
        if let Some(quick_play) = &options.quick_play {
            self.check_quick_play(id, quick_play).await?;
        }
        let Prepared {
            instance,
            resolved,
            mut selected,
            installed,
            host,
        } = self.prepare(id, toolkit, false, &mut on_stage).await?;

        let game_dir = self.paths.instance(id);
        tokio::fs::create_dir_all(&game_dir)
            .await
            .map_err(InstanceError::io(&game_dir))?;
        if installed.index.map_to_resources {
            map_to_resources(installer.paths(), &installed.index, &game_dir).await?;
        }

        let client_jar = installer.paths().game_jar(&resolved.game, Side::Client);
        let mut skipped = self.sync(id, Some(&client_jar)).await;
        if !self.sync_packs(id, content, Some(&client_jar)).await {
            skipped.push(SyncKind::ResourcePacks);
        }
        selected.warnings.extend(
            skipped
                .into_iter()
                .map(|sync| LaunchWarning::SyncSkipped { sync }),
        );

        let quick_play = match &options.quick_play {
            Some(quick_play) => Some(
                quick_play::target(&resolved.info, quick_play, &installer.paths().bundle_dir())
                    .await?,
            ),
            None => None,
        };
        let account = account::credentials(auth, options.account).await?;
        on_stage(Stage::Starting);
        let defaults = settings::defaults(&self.db).await?;
        let settings = launch_settings(&instance, defaults);
        let memory_max = settings.memory_max;
        let mut spec = client::prepare(&Prepare {
            paths: installer.paths(),
            game_dir: &game_dir,
            resolved: &resolved,
            installed: &installed,
            runtime: &selected.runtime,
            settings: &settings,
            credentials: &account.credentials,
            quick_play: quick_play.as_ref(),
            os: host.os,
        })?;
        let detectable = detectable && client::make_detectable(&mut spec);
        tracing::debug!(?spec, "launch spec prepared");

        let java_path = spec.program.clone();
        let secrets = account.credentials.secrets();
        let child = runner
            .spawn(spec, &secrets)
            .map_err(InstanceError::io(&java_path))?;
        if let Some(pid) = child.pid() {
            let mut marker = RunningMarker::new(pid, memory_max).await;
            marker.detectable = detectable;
            marker
                .write(&game_dir)
                .await
                .map_err(InstanceError::io(&game_dir))?;
        }
        self.db.instances().set_last_played(id, Utc::now()).await?;
        if let Some(QuickPlay::Server { address }) = &options.quick_play {
            self.record_join(id, &ServerAddress::parse(address)?)
                .await?;
        }
        Ok(Launched {
            process: GameProcess::new(child, secrets, game_dir, memory_max),
            offline: account.offline,
            detectable,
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

    async fn prepare(
        &self,
        id: Uuid,
        toolkit: Toolkit<'_>,
        force: bool,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<Prepared, InstanceError> {
        let Toolkit {
            loaders,
            installer,
            java,
            runner,
        } = toolkit;
        on_stage(Stage::Resolving);
        let host = self.host.ok_or(InstanceError::UnsupportedPlatform)?;
        let instance = self.get(id).await?;
        let resolved = loaders
            .resolve(
                &instance.game_version,
                instance.loader,
                instance.loader_version.as_deref(),
            )
            .await?;
        let selected = java::select_java(java, &instance, &resolved.info, host, |progress| {
            on_stage(Stage::Java {
                done: progress.done_bytes,
                total: progress.total_bytes,
            });
        })
        .await?;
        let target = InstallTarget {
            side: Side::Client,
            os: host.os,
            runtime: &selected.runtime,
            runner,
        };
        let installed = installer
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

fn launch_settings(instance: &Instance, defaults: LaunchDefaults) -> LaunchSettings {
    LaunchSettings {
        memory_max: instance.memory_max.unwrap_or(defaults.memory_max),
        jvm_args: instance.jvm_args.clone().unwrap_or(defaults.jvm_args),
        resolution: instance.resolution.or(defaults.resolution),
    }
}
