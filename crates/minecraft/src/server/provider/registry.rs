use std::sync::Arc;

use super::{JvmToolkit, Recognised, ServerProvider, SoftwareVersion, jvm};
use crate::loader::{matching, recommended};
use crate::server::properties::PropertiesFiles;
use crate::server::{Sample, ServerError};

pub(in crate::server) struct Providers {
    registered: Vec<Box<dyn ServerProvider>>,
}

impl Providers {
    pub(in crate::server) fn new(jvm: JvmToolkit, properties: Arc<PropertiesFiles>) -> Self {
        Self {
            registered: jvm::providers(jvm, properties),
        }
    }

    pub(in crate::server) fn all(&self) -> impl Iterator<Item = &dyn ServerProvider> {
        self.registered.iter().map(AsRef::as_ref)
    }

    pub(in crate::server) fn get(
        &self,
        software: &str,
    ) -> Result<&dyn ServerProvider, ServerError> {
        self.registered
            .iter()
            .find(|provider| provider.profile().id == software)
            .map(AsRef::as_ref)
            .ok_or_else(|| ServerError::UnknownSoftware {
                software: software.to_owned(),
                available: self
                    .registered
                    .iter()
                    .map(|provider| provider.profile().id)
                    .collect(),
            })
    }

    pub(in crate::server) fn recognise(&self, sample: &Sample) -> Option<(&str, Recognised)> {
        self.registered
            .iter()
            .filter_map(|provider| Some((provider.profile().id, provider.recognise(sample)?)))
            .max_by(|(_, a), (_, b)| a.certainty.cmp(&b.certainty))
    }

    pub(in crate::server) async fn update(
        &self,
        software: &str,
        game: &str,
        installed: &str,
    ) -> Result<Option<SoftwareVersion>, ServerError> {
        let mut available = self.get(software)?.versions(game).await?;
        let position = |id: &str| available.iter().position(|version| version.id == id);
        let Some(newest) = recommended(&available).and_then(|version| position(&version.id)) else {
            return Ok(None);
        };
        let is_newer = position(installed).is_none_or(|installed| newest < installed);
        Ok(is_newer.then(|| available.swap_remove(newest)))
    }

    pub(in crate::server) async fn choose(
        &self,
        software: &str,
        game: &str,
        requested: Option<String>,
    ) -> Result<Option<String>, ServerError> {
        let available = self.get(software)?.versions(game).await?;
        let Some(version) = requested else {
            return Ok(recommended(&available).map(|candidate| candidate.id.clone()));
        };
        match matching(&available, &version) {
            Some(candidate) => Ok(Some(candidate.id.clone())),
            None => Err(ServerError::UnknownSoftwareVersion {
                software: software.to_owned(),
                version,
                game: game.to_owned(),
            }),
        }
    }
}
