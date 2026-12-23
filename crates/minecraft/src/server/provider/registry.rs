use std::sync::Arc;

use super::{JvmToolkit, ServerProvider, jvm};
use crate::loader::{matching, recommended};
use crate::server::ServerError;
use crate::server::properties::PropertiesFiles;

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
