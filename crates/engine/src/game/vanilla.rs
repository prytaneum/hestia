//! Vanilla (Mojang) — server jar and client, resolved straight from a version's
//! piston-meta detail JSON.

use std::borrow::Cow;
use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use kernel::vetting::Policy;
use minecraft::meta::mojang;
use proto::minecraft::{Edition, GameVersion};

use super::catalogue::mojang as piston;
use super::provider::{FlavorInfo, FlavorProvider, BOTH_SIDES};
use crate::net::hosts;
use proto::profile::{InstanceProfile, ServerJar, ServerLaunch, ServerProfile, ServerRuntime};

pub(super) const ID: &str = "vanilla";

const INFO: FlavorInfo = FlavorInfo {
    id: Cow::Borrowed(ID),
    name: Cow::Borrowed("Vanilla"),
    summary: Cow::Borrowed("Mojang's game, unchanged. Takes datapacks only — no mods or plugins."),
    edition: Edition::Java,
    loads: None,
    requires: Cow::Borrowed(&[]),
    sides: BOTH_SIDES,
    loader: None,
    compatible: Cow::Borrowed(&[]),
    interchange: Cow::Borrowed(&[]),
};

pub struct Vanilla;

#[async_trait]
impl FlavorProvider for Vanilla {
    fn info(&self) -> &FlavorInfo {
        &INFO
    }

    async fn versions(&self) -> Result<Vec<GameVersion>> {
        piston::versions().await
    }

    fn download_policy(&self, _url: &str) -> Arc<Policy> {
        hosts::mojang()
    }

    async fn resolve_server(&self, game: &str, _: Option<&str>) -> Result<ServerProfile> {
        let version = piston::version_json(game).await?;
        Ok(ServerProfile {
            flavor: ID.to_string(),
            game_version: game.to_string(),
            loader_version: None,
            runtime: ServerRuntime::Java {
                jar: ServerJar::Download(mojang::server_artifact(&version)?),
                launch: ServerLaunch::Jar,
                java_major: mojang::java_major(&version),
                jvm_args: Vec::new(),
            },
        })
    }

    async fn resolve_client(&self, game: &str, _: Option<&str>) -> Result<InstanceProfile> {
        let version = piston::version_json(game).await?;
        Ok(InstanceProfile {
            flavor: ID.to_string(),
            game_version: game.to_string(),
            loader_version: None,
            client: mojang::client_artifact(&version)?,
            libraries: mojang::libraries(&version),
            natives: mojang::natives(&version),
            asset_index: mojang::asset_index(&version)?,
            java_major: mojang::java_major(&version),
            main_class: mojang::main_class(&version),
            jvm_args: mojang::jvm_args(&version),
            game_args: mojang::game_args(&version),
        })
    }
}
