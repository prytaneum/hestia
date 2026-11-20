//! A flavor provider whose one flavor's versions are the ids of the processes
//! `hestia:game/processes` lets it see.

#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/game/wit"],
    inline: "package test:tracked; world guest { include hestia:game/flavor-plugin@0.1.0; import hestia:game/processes@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::game::flavor_provider::{FlavorDecl, Guest, PlannedFile};
use crate::hestia::game::processes;
use crate::hestia::game::types::{
    Edition, GameVersion, InstanceProfile, ServerProfile, Side, VersionKind,
};
use crate::hestia::kernel::types::PluginError;

struct Tracked;

impl Guest for Tracked {
    fn flavors() -> Vec<FlavorDecl> {
        vec![FlavorDecl {
            id: "t".into(),
            name: "Tracked".into(),
            summary: "Lists the processes it may see".into(),
            edition: Edition::Java,
            sides: vec![Side::Server],
            platforms: Vec::new(),
            loads: None,
            requires: Vec::new(),
            loader: None,
            compatible: Vec::new(),
            interchange: Vec::new(),
        }]
    }

    fn versions(_flavor: String) -> Result<Vec<GameVersion>, PluginError> {
        Ok(processes::tracked()?
            .into_iter()
            .map(|process| GameVersion {
                id: process.id,
                kind: VersionKind::Release,
                stable: true,
            })
            .collect())
    }

    fn loader_versions(_: String, _: String) -> Result<Vec<String>, PluginError> {
        Err(PluginError::Unsupported)
    }

    fn resolve_server(
        _: String,
        _: String,
        _: Option<String>,
    ) -> Result<ServerProfile, PluginError> {
        Err(PluginError::Unsupported)
    }

    fn resolve_client(
        _: String,
        _: String,
        _: Option<String>,
    ) -> Result<InstanceProfile, PluginError> {
        Err(PluginError::Unsupported)
    }

    fn install_plan(
        _: String,
        _: Side,
        _: String,
        _: Option<String>,
        _: Vec<String>,
    ) -> Result<Vec<PlannedFile>, PluginError> {
        Err(PluginError::Unsupported)
    }
}

export!(Tracked);
