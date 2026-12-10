use common::schema::Document;
use kernel::same_key;
use proto::plugin::{Choice, Grant, PluginSource};
use serde::{Deserialize, Serialize};

use crate::trust::Repository;

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Source {
    #[default]
    Dev,
    Repository {
        repository: String,
        repository_key: String,
        author: String,
    },
}

impl Source {
    pub fn signer(&self) -> Option<(&str, &str)> {
        match self {
            Source::Dev => None,
            Source::Repository {
                repository, author, ..
            } => Some((repository, author)),
        }
    }

    pub fn vouched_by(&self, repository: &Repository) -> bool {
        matches!(self, Source::Repository { repository: id, repository_key, .. }
            if *id == repository.id && same_key(repository_key, &repository.key))
    }

    pub fn public(&self) -> PluginSource {
        match self {
            Source::Dev => PluginSource::Dev,
            Source::Repository { .. } => PluginSource::Repository,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Approval {
    pub digest: String,
    pub grant: Grant,
    pub choice: Choice,
    pub source: Source,
    pub revoked: Option<String>,
}

impl Document for Approval {
    const NAME: &'static str = "approval.json";
}
