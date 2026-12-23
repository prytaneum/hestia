use std::collections::HashSet;
use ts_rs::TS;

use async_trait::async_trait;
use serde::Serialize;

use super::{LoaderError, LoaderKind, VersionPatch};
use crate::content::ContentKind;

#[async_trait]
pub(super) trait Loader: Send + Sync {
    fn kind(&self) -> LoaderKind;

    fn name(&self) -> &'static str;

    fn versioned(&self) -> bool;

    fn content(&self) -> &'static [ContentKind];

    fn mod_manifests(&self) -> &'static [&'static str];

    fn installed_as(&self) -> Option<&'static str>;

    async fn games(&self) -> Result<GameSupport, LoaderError>;

    async fn versions(&self, game: &str) -> Result<Vec<LoaderVersion>, LoaderError>;

    async fn patch(&self, game: &str, version: &str) -> Result<Option<VersionPatch>, LoaderError>;
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct LoaderVersion {
    pub id: String,
    pub stable: bool,
}

pub(super) enum GameSupport {
    Any,
    Only(HashSet<String>),
}

impl GameSupport {
    pub(super) fn allows(&self, game: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Only(games) => games.contains(game),
        }
    }
}
