use proto::plugin::{PluginState, PluginUiBundleResult, UiMessages};

use super::super::{find, Kind, Plugins};
use super::read;
use crate::bundle::{Catalogue, ENTRY};
use crate::error::{PackageError, PluginError};
use crate::install::Package;

impl Plugins {
    /// The package as it lies on disk, once it derives the digest the user approved.
    async fn verified_ui(&self, id: &str) -> Result<Package, PluginError> {
        let enabled = {
            let slots = self.slots();
            let slot = &slots[find(&slots, id)?];
            match slot.kind {
                Kind::Builtin(_) => return Err(PluginError::Builtin(id.to_owned())),
                Kind::Guest(_) => slot.state == PluginState::Enabled,
            }
        };
        if !enabled {
            return Err(PluginError::NotEnabled(id.to_owned()));
        }
        let package = read(&self.store.dir(id), Package::installed).await?;
        if package.manifest.id != id {
            return Err(PackageError::Renamed(package.manifest.id).into());
        }
        let record = self.store.record(id).unwrap_or_default();
        let inspection = self.inspection(&package, &record.source).await?;
        if record.digest != inspection.approval_digest {
            tracing::warn!(plugin = id, "stored package no longer matches its approval");
            return Err(PluginError::Changed(id.to_owned()));
        }
        if package
            .bundle
            .module()
            .map_err(PackageError::from)?
            .is_none()
        {
            return Err(PluginError::Arguments(format!(
                "plugin '{id}' has no UI module"
            )));
        }
        Ok(package)
    }

    pub async fn ui_bundle(
        &self,
        id: &str,
        locale: Option<&str>,
    ) -> Result<PluginUiBundleResult, PluginError> {
        let package = self.verified_ui(id).await?;
        let catalogue = &package.catalogue;
        Ok(PluginUiBundleResult {
            digest: package.bundle.digest(),
            messages: messages(catalogue, locale.unwrap_or_default()),
            fallback: messages(catalogue, catalogue.default_locale()),
        })
    }

    /// The module's entry script, when the package still has the digest the frame was asked at.
    pub async fn ui_entry(&self, id: &str, digest: &str) -> Result<String, PluginError> {
        let package = self.verified_ui(id).await?;
        if package.bundle.digest() != digest {
            return Err(PluginError::Changed(id.to_owned()));
        }
        let entry = package
            .bundle
            .get(ENTRY)
            .ok_or_else(|| PluginError::Arguments(format!("plugin '{id}' has no {ENTRY}")))?;
        String::from_utf8(entry.to_vec())
            .map_err(|_| PluginError::Arguments(format!("{ENTRY} of '{id}' is not UTF-8 text")))
    }
}

fn messages(catalogue: &Catalogue, locale: &str) -> UiMessages {
    let (tag, texts) = catalogue.texts(locale);
    UiMessages {
        locale: tag.to_owned(),
        messages: texts
            .map(|texts| texts.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default(),
    }
}
