use std::collections::BTreeMap;

use super::provider::Certainty;
use super::{PortHolder, ServerError, ServerManager};
use crate::content::ContentKind;

#[derive(Debug, Clone, Default)]
pub struct Sample {
    pub files: Vec<String>,
    pub contents: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct FoundServer {
    pub software: Option<String>,
    pub replaces: Option<String>,
    pub software_version: Option<String>,
    pub game_version: Option<String>,
    pub port: Option<PortFound>,
    pub worlds: Vec<String>,
    pub content: Vec<(ContentKind, usize)>,
}

#[derive(Debug, Clone)]
pub struct PortFound {
    pub port: u16,
    pub holder: Option<PortHolder>,
}

impl Sample {
    pub(super) fn read(&self, file: &str) -> Option<&str> {
        self.contents.get(file).map(String::as_str)
    }

    pub(super) fn files_in(&self, folder: &str) -> impl Iterator<Item = &str> {
        self.files
            .iter()
            .filter_map(move |file| file.strip_prefix(folder)?.strip_prefix('/'))
            .filter(|name| !name.contains('/'))
    }
}

impl ServerManager {
    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn inspect(&self, sample: &Sample) -> Result<FoundServer, ServerError> {
        let Some((id, found)) = self.providers.recognise(sample) else {
            return Ok(FoundServer::default());
        };
        let name = self.providers.get(id)?.profile().name;
        let port = match found.port {
            Some(port) => Some(PortFound {
                port,
                holder: self.used_ports(None).await?.remove(&port),
            }),
            None => None,
        };
        let (software, replaces) = match found.certainty {
            Certainty::Possible => (None, None),
            Certainty::Replaces(replaced) if replaced != name => {
                (Some(id.to_owned()), Some(replaced))
            }
            Certainty::Replaces(_) | Certainty::Likely | Certainty::Exact => {
                (Some(id.to_owned()), None)
            }
        };
        Ok(FoundServer {
            software,
            replaces,
            software_version: found.software_version,
            game_version: found.game_version,
            port,
            worlds: found.worlds,
            content: found.content,
        })
    }
}
