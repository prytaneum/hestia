use std::path::Path;

use async_trait::async_trait;

use super::SoftwareVersion;
use crate::process::LaunchSpec;
use crate::server::ServerError;
use crate::server::ports::{PortSpec, Ports};

#[async_trait]
pub(in crate::server) trait ServerProvider: Send + Sync {
    fn id(&self) -> &'static str;

    fn ports(&self) -> &'static [PortSpec];

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError>;

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError>;
}

pub(in crate::server) struct Setup<'a> {
    pub dir: &'a Path,
    pub game_version: &'a str,
    pub software_version: Option<&'a str>,
    pub ports: &'a Ports,
    pub memory_max: u32,
    pub jvm_args: &'a [String],
    pub note: &'a (dyn Fn(String) + Send + Sync),
}

impl<'a> Setup<'a> {
    pub fn required_version(&self, software: &str) -> Result<&'a str, ServerError> {
        self.software_version
            .ok_or_else(|| ServerError::UnknownSoftwareVersion {
                software: software.to_owned(),
                version: String::new(),
                game: self.game_version.to_owned(),
            })
    }
}

pub(in crate::server) struct Launch {
    pub spec: LaunchSpec,
    pub ready: Vec<String>,
    pub stop: String,
    pub completes: bool,
}
