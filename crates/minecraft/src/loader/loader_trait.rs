use std::collections::HashSet;

use async_trait::async_trait;
use serde::Serialize;

use super::{LoaderError, LoaderKind, VersionPatch};

#[async_trait]
pub(super) trait Loader: Send + Sync {
    fn kind(&self) -> LoaderKind;

    async fn games(&self) -> Result<GameSupport, LoaderError>;

    async fn versions(&self, game: &str) -> Result<Vec<LoaderVersion>, LoaderError>;

    async fn patch(&self, game: &str, version: &str) -> Result<Option<VersionPatch>, LoaderError>;
}

#[derive(Debug, Clone, Serialize)]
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
