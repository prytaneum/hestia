use super::{Project, ProviderId, Version};
use crate::content::ContentKind;
use crate::game::Side;
use crate::loader::LoaderKind;

#[derive(Debug, Clone)]
pub struct PackManifest {
    pub name: String,
    pub version: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub(crate) provider: ProviderId,
    pub(crate) side: Side,
    pub(crate) files: Vec<PackEntry>,
    pub(crate) overrides: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum PackEntry {
    File {
        path: String,
        url: String,
        sha1: Option<String>,
        size: u64,
    },
    Project(PackReference),
}

#[derive(Debug, Clone)]
pub(crate) struct PackReference {
    pub project_id: String,
    pub version_id: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PackFile {
    pub kind: Option<ContentKind>,
    pub project: Option<Project>,
    pub client_only: bool,
    pub version: Version,
}
