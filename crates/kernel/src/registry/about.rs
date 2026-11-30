use std::path::PathBuf;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use proto::error::IoOp;
use proto::image::ImageFetchResult;
use proto::plugin::{PluginIcon, PluginReadme};

use super::{find, Kind, Plugins};
use crate::builtin::Descriptor;
use crate::error::{PackageError, PluginError};
use crate::icon::Icon;
use crate::readme::Readme;

enum Origin {
    Builtin(Descriptor),
    /// The installed package's directory, when it has the file.
    Guest(Option<PathBuf>),
}

impl Plugins {
    fn origin(&self, id: &str, has: fn(&super::Guest) -> bool) -> Result<Origin, PluginError> {
        let slots = self.slots();
        Ok(match &slots[find(&slots, id)?].kind {
            Kind::Builtin(plugin) => Origin::Builtin(plugin.descriptor()),
            Kind::Guest(guest) => Origin::Guest(has(guest).then(|| self.store.dir(id))),
        })
    }

    /// The template of `key` for a plugin's `messages.text`; `None` when its catalogue lacks the
    /// key in `locale` and in its default locale.
    pub fn message(&self, plugin: &str, locale: Option<&str>, key: &str) -> Option<String> {
        let guest = self.guest(plugin)?;
        guest.catalogue.text(locale, key).map(str::to_owned)
    }

    pub async fn installed_icon(&self, id: &str) -> Result<PluginIcon, PluginError> {
        let icon = match self.origin(id, |guest| guest.has_icon)? {
            Origin::Builtin(descriptor) => descriptor
                .icon
                .map(|bytes| Icon::new(bytes.to_vec()))
                .transpose()
                .map_err(|error| PluginError::Invalid(error.to_string()))?,
            Origin::Guest(None) => None,
            Origin::Guest(Some(dir)) => read(move || Icon::installed(&dir)).await?,
        };
        Ok(PluginIcon {
            image: icon.map(|icon| ImageFetchResult {
                mime: icon.mime().to_owned(),
                bytes: STANDARD.encode(icon.bytes()),
            }),
        })
    }

    pub async fn installed_readme(&self, id: &str) -> Result<PluginReadme, PluginError> {
        let text = match self.origin(id, |guest| guest.has_readme)? {
            Origin::Builtin(descriptor) => {
                (!descriptor.readme.is_empty()).then(|| descriptor.readme.to_owned())
            }
            Origin::Guest(None) => None,
            Origin::Guest(Some(dir)) => read(move || Readme::installed(&dir))
                .await?
                .map(|readme| readme.text().to_owned()),
        };
        Ok(PluginReadme { text })
    }
}

async fn read<T, E>(
    read: impl FnOnce() -> Result<Option<T>, E> + Send + 'static,
) -> Result<Option<T>, PluginError>
where
    T: Send + 'static,
    E: Into<PackageError> + Send + 'static,
{
    tokio::task::spawn_blocking(read)
        .await
        .map_err(|error| PluginError::io(IoOp::Read, error))?
        .map_err(|error| PluginError::Package(error.into()))
}
