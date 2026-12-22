use std::sync::Arc;

use super::{JvmToolkit, ServerProvider, jvm};
use crate::loader::recommended;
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
            .find(|provider| provider.id() == software)
            .map(AsRef::as_ref)
            .ok_or_else(|| ServerError::UnknownSoftware {
                software: software.to_owned(),
                available: self
                    .registered
                    .iter()
                    .map(|provider| provider.id())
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
        match requested {
            Some(version) if available.iter().all(|candidate| candidate.id != version) => {
                Err(ServerError::UnknownSoftwareVersion {
                    software: software.to_owned(),
                    version,
                    game: game.to_owned(),
                })
            }
            Some(version) => Ok(Some(version)),
            None => Ok(recommended(&available).map(|candidate| candidate.id.clone())),
        }
    }
}
