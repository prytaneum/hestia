use std::borrow::Cow;
use std::convert::Infallible;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use ts_rs::TS;

use common::http::Client;
use serde::{Deserialize, Serialize};

use super::curseforge::CurseForge;
use super::hangar::Hangar;
use super::modrinth::Modrinth;
use super::{KeyStatus, Provider, Sort};
use crate::content::{ContentError, ContentKind};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct ProviderId(Cow<'static, str>);

impl ProviderId {
    pub const MODRINTH: Self = Self(Cow::Borrowed("modrinth"));
    pub const CURSEFORGE: Self = Self(Cow::Borrowed("curseforge"));
    pub const HANGAR: Self = Self(Cow::Borrowed("hangar"));
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ProviderId {
    type Err = Infallible;

    fn from_str(id: &str) -> Result<Self, Infallible> {
        Ok(Self(Cow::Owned(id.to_owned())))
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: ProviderId,
    pub name: String,
    pub kinds: Vec<ContentKind>,
    pub sorts: Vec<Sort>,
    pub environment: bool,
    pub key: Option<KeyStatus>,
}

pub(crate) struct Providers {
    registered: Vec<Box<dyn Provider>>,
}

impl Providers {
    pub(crate) fn new(http: Client, keys: &Path) -> Self {
        let curseforge = key_file(keys, &ProviderId::CURSEFORGE);
        Self {
            registered: vec![
                Box::new(Modrinth::new(http.clone())),
                Box::new(CurseForge::new(http.clone(), curseforge)),
                Box::new(Hangar::new(http)),
            ],
        }
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = &dyn Provider> {
        self.registered.iter().map(AsRef::as_ref)
    }

    pub(crate) fn offering(
        &self,
        kind: Option<ContentKind>,
    ) -> impl Iterator<Item = &dyn Provider> {
        self.all()
            .filter(move |provider| kind.is_none_or(|kind| provider.kinds().contains(&kind)))
    }

    pub(crate) async fn info(&self) -> Result<Vec<ProviderInfo>, ContentError> {
        let mut info = Vec::new();
        for provider in self.all() {
            info.push(ProviderInfo {
                id: provider.id(),
                name: provider.name().to_owned(),
                kinds: provider.kinds().to_vec(),
                sorts: provider.sorts().to_vec(),
                environment: provider.environment(),
                key: match provider.key() {
                    Some(key) => Some(key.status().await?),
                    None => None,
                },
            });
        }
        Ok(info)
    }

    pub(crate) fn find(&self, id: &ProviderId) -> Result<&dyn Provider, ContentError> {
        self.all()
            .find(|provider| provider.id() == *id)
            .ok_or_else(|| ContentError::NotFound(id.to_string()))
    }

    pub(crate) fn default_for(&self, kind: ContentKind) -> Result<ProviderId, ContentError> {
        self.all()
            .find(|provider| provider.kinds().contains(&kind))
            .map(Provider::id)
            .ok_or_else(|| ContentError::NotFound(kind.to_string()))
    }

    pub(crate) async fn ready(&self, id: &ProviderId) -> Result<&dyn Provider, ContentError> {
        let provider = self.find(id)?;
        if provider.available().await {
            Ok(provider)
        } else {
            Err(ContentError::MissingKey(provider.name().to_owned()))
        }
    }
}

fn key_file(keys: &Path, provider: &ProviderId) -> PathBuf {
    keys.join(format!("{provider}.key"))
}
