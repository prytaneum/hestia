use std::borrow::Cow;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;
use ts_rs::TS;

use common::http::Client;
use serde::{Deserialize, Serialize};

use super::curseforge::{CurseForge, KeyStore};
use super::modrinth::Modrinth;
use super::{Provider, Sort};
use crate::content::{ContentError, ContentKind};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct ProviderId(Cow<'static, str>);

impl ProviderId {
    pub const MODRINTH: Self = Self(Cow::Borrowed("modrinth"));
    pub const CURSEFORGE: Self = Self(Cow::Borrowed("curseforge"));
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
    pub kinds: Vec<ContentKind>,
    pub available: bool,
    pub environment: bool,
    pub sorts: Vec<Sort>,
}

pub(crate) struct Providers {
    registered: Vec<Arc<dyn Provider>>,
    pub(crate) curseforge: Arc<CurseForge>,
    pub(crate) modrinth: Arc<Modrinth>,
}

impl Providers {
    pub(crate) fn new(http: Client, keys: KeyStore) -> Self {
        let curseforge = Arc::new(CurseForge::new(http.clone(), keys));
        let modrinth = Arc::new(Modrinth::new(http));
        Self {
            registered: vec![modrinth.clone(), curseforge.clone()],
            curseforge,
            modrinth,
        }
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = &dyn Provider> {
        self.registered.iter().map(AsRef::as_ref)
    }

    pub(crate) async fn info(&self) -> Vec<ProviderInfo> {
        let mut info = Vec::new();
        for provider in self.all() {
            info.push(ProviderInfo {
                id: provider.id(),
                kinds: provider.kinds().to_vec(),
                available: provider.available().await,
                environment: provider.environment(),
                sorts: provider.sorts().to_vec(),
            });
        }
        info
    }

    pub(crate) async fn ready(&self, id: &ProviderId) -> Result<&dyn Provider, ContentError> {
        let provider = self
            .all()
            .find(|provider| provider.id() == *id)
            .ok_or_else(|| ContentError::NotFound(id.to_string()))?;
        if provider.available().await {
            Ok(provider)
        } else {
            Err(ContentError::MissingKey)
        }
    }
}
