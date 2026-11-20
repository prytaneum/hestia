//! A flavor a WASM plugin offers through `flavor-provider`, as the engine's
//! [`FlavorProvider`]. The plugin only answers: every file it names is fetched
//! here, under the hosts the user granted it.

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use anyhow::{bail, Result};
use async_trait::async_trait;
use kernel::game::{FlavorDecl, Side as PluginSide};
use kernel::vetting::Policy;
use kernel::Provider;
use proto::minecraft::GameVersion;

use crate::download::Downloader;
use crate::minecraft::materialize::{safe_join, OnProgress};
use crate::minecraft::profile::{InstanceProfile, ServerLaunch, ServerProfile, ServerRuntime};
use crate::minecraft::{
    FlavorInfo, FlavorProvider, InstallRequest, Prerequisite, ResolveRequest, Side, BOTH_SIDES,
    CLIENT_ONLY, SERVER_ONLY,
};
use proto::error::ErrorInfo;

pub(super) struct Hosted {
    provider: Provider,
    local: String,
    info: FlavorInfo,
}

impl Hosted {
    pub(super) fn new(provider: Provider, decl: FlavorDecl) -> Self {
        let id = format!("{}.{}", provider.plugin(), decl.id);
        let sides = match (
            decl.sides.contains(&PluginSide::Server),
            decl.sides.contains(&PluginSide::Client),
        ) {
            (true, true) => BOTH_SIDES,
            (true, false) => SERVER_ONLY,
            (false, true) => CLIENT_ONLY,
            (false, false) => &[],
        };
        let info = FlavorInfo {
            id: Cow::Owned(id),
            name: Cow::Owned(decl.name),
            summary: Cow::Owned(decl.summary),
            edition: decl.edition,
            loads: decl.loads,
            requires: Cow::Owned(
                decl.requires
                    .into_iter()
                    .map(|required| Prerequisite {
                        command: required.command.into(),
                        name: required.name.into(),
                        url: required.url.into(),
                    })
                    .collect(),
            ),
            sides,
            loader: decl.loader.map(Cow::Owned),
            compatible: Cow::Owned(decl.compatible.into_iter().map(Cow::Owned).collect()),
            interchange: Cow::Owned(
                decl.interchange
                    .into_iter()
                    .map(|(format, loader)| (Cow::Owned(format), Cow::Owned(loader)))
                    .collect(),
            ),
        };
        Hosted {
            provider,
            local: decl.id,
            info,
        }
    }
}

/// Every path a plugin's profile makes the engine run or read stays inside the
/// entry: its executable and its argument files.
fn confined(profile: &ServerProfile) -> Result<()> {
    let root = Path::new("");
    match &profile.runtime {
        ServerRuntime::Native { executable, .. } => {
            safe_join(root, executable)?;
        }
        ServerRuntime::Java {
            launch: ServerLaunch::ArgsFile(file),
            ..
        } => {
            for path in file.paths() {
                safe_join(root, path)?;
            }
        }
        ServerRuntime::Java { .. } => {}
    }
    Ok(())
}

fn plugin_side(side: Side) -> PluginSide {
    match side {
        Side::Server => PluginSide::Server,
        Side::Client => PluginSide::Client,
    }
}

#[async_trait]
impl FlavorProvider for Hosted {
    fn info(&self) -> &FlavorInfo {
        &self.info
    }

    async fn versions(&self) -> Result<Vec<GameVersion>> {
        Ok(self
            .provider
            .versions(&self.local)
            .await
            .map_err(ErrorInfo::from)?)
    }

    async fn loader_versions(&self, game: &str) -> Result<Vec<String>> {
        Ok(self
            .provider
            .loader_versions(&self.local, game)
            .await
            .map_err(ErrorInfo::from)?)
    }

    async fn resolve_server(&self, request: &ResolveRequest<'_>) -> Result<ServerProfile> {
        let profile = self
            .provider
            .resolve_server(
                &self.local,
                &request.version,
                request.loader_version.as_deref(),
            )
            .await
            .map_err(ErrorInfo::from)?;
        confined(&profile)?;
        Ok(ServerProfile {
            flavor: self.info.id.to_string(),
            ..profile
        })
    }

    async fn resolve_client(&self, request: &ResolveRequest<'_>) -> Result<InstanceProfile> {
        let profile = self
            .provider
            .resolve_client(
                &self.local,
                &request.version,
                request.loader_version.as_deref(),
            )
            .await
            .map_err(ErrorInfo::from)?;
        Ok(InstanceProfile {
            flavor: self.info.id.to_string(),
            ..profile
        })
    }

    fn download_policy(&self, _url: &str) -> Arc<Policy> {
        self.provider.policy()
    }

    async fn install(
        &self,
        side: Side,
        request: &InstallRequest<'_>,
        on: OnProgress<'_>,
    ) -> Result<()> {
        let plan = self
            .provider
            .install_plan(
                &self.local,
                plugin_side(side),
                request.game_version,
                request.loader_version,
                request.built,
            )
            .await
            .map_err(ErrorInfo::from)?;
        let downloader = Downloader::new(request.cache, self.provider.policy());
        for file in plan {
            if !request.built.contains(&file.path) {
                bail!(
                    "the plan of {} names '{}', which the profile does not name as built",
                    self.info.id,
                    file.path
                );
            }
            on.check()?;
            tracing::info!(flavor = %self.info.id, path = file.path, "fetching a planned file");
            downloader
                .fetch(
                    &file.artifact.url,
                    &safe_join(request.root, &file.path)?,
                    file.artifact.checksum.as_ref(),
                    &|_| Ok(()),
                )
                .await?;
        }
        Ok(())
    }
}
