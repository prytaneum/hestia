//! What the host knows of a plugin's provider: the records its exports answer
//! in, as the launcher's own types. The engine turns them into its provider
//! traits; the kernel never learns those.

use proto::content::ContentKind;
use proto::download::Checksum;
use proto::minecraft::{Artifact, Edition};

use crate::manifest::Os;

/// The half of the game a flavor serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Server,
    Client,
}

/// A CPU architecture a runtime is built for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X64,
    Aarch64,
}

/// A tool a flavor needs on the machine, with where to get it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prerequisite {
    pub command: String,
    pub name: String,
    pub url: String,
}

/// One flavor a plugin offers. The engine lists it as `<plugin>.<id>`.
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

/// A file an install plan has the host fetch under the entry's root.
#[derive(Debug, Clone)]
pub struct PlannedFile {
    pub artifact: Artifact,
    pub path: String,
}

/// One resolved build of a runtime a plugin names.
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
