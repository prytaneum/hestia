use std::path::Path;

use async_trait::async_trait;
use common::download::Progress;
use serde::{Deserialize, Serialize};

use super::SoftwareVersion;
use crate::content::ContentKind;
use crate::loader::GameVersion;
use crate::process::LaunchSpec;
use crate::server::ports::{PortSpec, Ports};
use crate::server::{Sample, ServerError, Stage};

#[async_trait]
pub(in crate::server) trait ServerProvider: Send + Sync {
    fn profile(&self) -> &SoftwareProfile;

    fn recognise(&self, sample: &Sample) -> Option<Recognised>;

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError>;

    async fn default_properties(
        &self,
        game: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, ServerError>;

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError>;

    async fn java_versions(&self, game: &str) -> Result<Option<JavaVersions>, ServerError>;

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError>;
}

pub(in crate::server) struct SoftwareProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub kinds: &'static [ContentKind],
    pub loaders: &'static [&'static str],
    pub root_file: &'static str,
    pub evidence: &'static [&'static str],
    pub worlds: WorldLayout,
    pub ports: &'static [PortSpec],
    pub commands: Commands,
    pub logs: LogLayout,
    pub icon: Option<IconFile>,
}

#[derive(Debug, Clone)]
pub struct JavaVersions {
    pub required: u32,
    pub available: Vec<u32>,
}

#[derive(Clone, Copy)]
pub(in crate::server) struct LogLayout {
    pub logs: &'static str,
    pub current: &'static str,
    pub log_name: &'static str,
    pub time: &'static str,
    pub entry: &'static str,
    pub level: &'static str,
    pub reports: &'static str,
    pub report_name: &'static str,
    pub cause: &'static str,
    pub trace: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub(in crate::server) struct IconFile {
    pub name: &'static str,
    pub size: u32,
}

#[derive(Debug, Clone)]
pub(in crate::server) struct Recognised {
    pub certainty: Certainty,
    pub software_version: Option<String>,
    pub game_version: Option<String>,
    pub port: Option<u16>,
    pub worlds: Vec<String>,
    pub content: Vec<(ContentKind, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::server) enum Certainty {
    Possible,
    Likely,
    Replaces(String),
    Exact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::server) enum WorldLayout {
    Vanilla,
    Bukkit,
}

pub(in crate::server) struct Commands {
    pub announce: &'static str,
    pub pause_saving: &'static str,
    pub save: &'static str,
    pub is_saved: fn(&str) -> bool,
    pub resume_saving: &'static str,
    pub namespace: &'static str,
    pub request: Option<&'static str>,
    pub is_whitelist: fn(&str, bool) -> bool,
}

pub(in crate::server) struct Setup<'a> {
    pub dir: &'a Path,
    pub game_version: &'a str,
    pub software_version: Option<&'a str>,
    pub ports: &'a Ports,
    pub memory_max: u32,
    pub jvm_args: &'a [String],
    pub java: Option<u32>,
    pub note: &'a (dyn Fn(String) + Send + Sync),
    pub on_stage: &'a (dyn Fn(Stage) + Send + Sync),
}

impl<'a> Setup<'a> {
    pub fn downloading(&self, progress: Progress) {
        (self.on_stage)(Stage::Downloading(progress));
    }

    pub fn required_version(&self, software: &str) -> Result<&'a str, ServerError> {
        self.software_version
            .ok_or_else(|| ServerError::UnknownSoftwareVersion {
                software: software.to_owned(),
                version: String::new(),
                game: self.game_version.to_owned(),
            })
    }
}

pub(in crate::server) struct Launch {
    pub spec: LaunchSpec,
    pub ready: Vec<String>,
    pub stop: String,
    pub players: Option<PlayerLines>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::server) struct PlayerLines {
    pub joined: String,
    pub left: String,
}
