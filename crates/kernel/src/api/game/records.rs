use proto::content::ContentKind;
use proto::download::Checksum;
use proto::minecraft::{Artifact, Edition};

use crate::manifest::Os;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Server,
    Client,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X64,
    Aarch64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prerequisite {
    pub command: String,
    pub name: String,
    pub url: String,
}

/// The engine lists it as `<plugin>.<id>`.
#[derive(Debug, Clone)]
pub struct FlavorDecl {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub edition: Edition,
    pub sides: Vec<Side>,
    /// Empty is every platform.
    pub platforms: Vec<Os>,
    pub loads: Option<ContentKind>,
    pub requires: Vec<Prerequisite>,
    pub loader: Option<String>,
    pub compatible: Vec<String>,
    pub interchange: Vec<(String, String)>,
}

impl FlavorDecl {
    pub fn runs_here(&self) -> bool {
        self.platforms.is_empty() || self.platforms.iter().any(|os| os.is_current())
    }
}

#[derive(Debug, Clone)]
pub struct PlannedFile {
    pub artifact: Artifact,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct JavaPackage {
    pub vendor: String,
    pub major: i32,
    pub release_name: String,
    pub url: String,
    pub archive_name: String,
    pub checksum: Checksum,
    pub size: u64,
}
