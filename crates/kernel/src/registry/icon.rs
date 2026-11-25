use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use proto::error::IoOp;
use proto::image::ImageFetchResult;
use proto::plugin::PluginIcon;

use super::Plugins;
use crate::error::{PackageError, PluginError};
use crate::icon::Icon;

impl Plugins {
    pub async fn installed_icon(&self, id: &str) -> Result<PluginIcon, PluginError> {
        if !self.listed(id)?.has_icon {
            return Ok(PluginIcon::default());
        }
        let dir = self.store.dir(id);
        let icon = tokio::task::spawn_blocking(move || Icon::installed(&dir))
            .await
            .map_err(|error| PluginError::io(IoOp::Read, error))?
            .map_err(PackageError::from)?;
        Ok(PluginIcon {
            image: icon.map(|icon| ImageFetchResult {
                mime: icon.mime().to_owned(),
                bytes: STANDARD.encode(icon.bytes()),
            }),
        })
    }
}
