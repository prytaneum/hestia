use std::sync::Arc;

use proto::error::IoOp;
use proto::plugin::{PluginState, PluginUiBundleResult, UiMessages};
use tokio::sync::OwnedSemaphorePermit;

use super::super::{find, Kind, Plugins};
use super::{Guest, Ui};
use crate::bundle::Catalogue;
use crate::error::PluginError;
use crate::vetting::Policy;

pub struct UiGrant {
    pub policy: Policy,
    _slot: OwnedSemaphorePermit,
}

impl Plugins {
    pub(in crate::registry) fn enabled_ui(
        &self,
        id: &str,
    ) -> Result<(Arc<Guest>, Ui), PluginError> {
        let slots = self.slots();
        let slot = &slots[find(&slots, id)?];
        let Kind::Guest(guest) = &slot.kind else {
            return Err(PluginError::NoUi(id.to_owned()));
        };
        if slot.state != PluginState::Enabled {
            return Err(PluginError::NotEnabled(id.to_owned()));
        }
        let ui = guest
            .ui
            .clone()
            .ok_or_else(|| PluginError::NoUi(id.to_owned()))?;
        Ok((guest.clone(), ui))
    }

    pub fn ui_bundle(
        &self,
        id: &str,
        locale: Option<&str>,
    ) -> Result<PluginUiBundleResult, PluginError> {
        let (guest, ui) = self.enabled_ui(id)?;
        let catalogue = &guest.catalogue;
        Ok(PluginUiBundleResult {
            digest: ui.digest,
            messages: messages(catalogue, locale.unwrap_or_default()),
            fallback: messages(catalogue, catalogue.default_locale()),
        })
    }

    /// The entry script, once the bundle on disk hashes to the digest the plugin was loaded with
    /// and the frame was asked at.
    pub async fn ui_entry(&self, id: &str, digest: &str) -> Result<String, PluginError> {
        let (_, ui) = self.enabled_ui(id)?;
        if ui.digest != digest {
            return Err(PluginError::Changed(id.to_owned()));
        }
        self.ui_member(id, &ui, &ui.entry)
            .await?
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or_else(|| PluginError::Changed(id.to_owned()))
    }

    /// A file of the package's `assets/` for an image the plugin draws, once the bundle on disk
    /// hashes to the digest the plugin was loaded with and the caller asked at. A path the package
    /// does not list is refused before the bundle is read, and a read takes one of the plugin's UI
    /// slots like a `plugin.ui.fetch`.
    pub async fn ui_asset(
        &self,
        id: &str,
        digest: &str,
        path: &str,
    ) -> Result<Vec<u8>, PluginError> {
        let (_, ui) = self.enabled_ui(id)?;
        if ui.digest != digest {
            return Err(PluginError::Changed(id.to_owned()));
        }
        if !path.starts_with("assets/") {
            return Err(PluginError::AssetPath(path.to_owned()));
        }
        if !ui.assets.contains(path) {
            return Err(PluginError::NoAsset(path.to_owned()));
        }
        let _slot = self.ui_slot(id, false)?;
        self.ui_member(id, &ui, path)
            .await?
            .ok_or_else(|| PluginError::NoAsset(path.to_owned()))
    }

    /// The hosts an enabled UI plugin was granted, for an image it draws, held with one of its long
    /// UI slots (`busy` when none is free) until dropped.
    pub fn ui_grant(&self, id: &str) -> Result<UiGrant, PluginError> {
        let (guest, _) = self.enabled_ui(id)?;
        Ok(UiGrant {
            policy: guest.reach.policy.clone(),
            _slot: self.ui_slot(id, true)?,
        })
    }

    fn ui_slot(&self, id: &str, long: bool) -> Result<OwnedSemaphorePermit, PluginError> {
        self.sandbox()?
            .admit_ui(id, long)
            .ok_or_else(|| PluginError::Busy(id.to_owned()))
    }

    async fn ui_member(
        &self,
        id: &str,
        ui: &Ui,
        name: &str,
    ) -> Result<Option<Vec<u8>>, PluginError> {
        let (store, owned, name) = (self.store.clone(), id.to_owned(), name.to_owned());
        let digest = ui.digest.clone();
        tokio::task::spawn_blocking(move || {
            let bundle = store.read_bundle(&owned)?;
            if bundle.digest() != digest {
                tracing::warn!(
                    plugin = owned,
                    "stored UI bundle no longer matches its approval"
                );
                return Err(PluginError::Changed(owned));
            }
            Ok(bundle.get(&name).map(<[u8]>::to_vec))
        })
        .await
        .map_err(|error| PluginError::io(IoOp::Read, error))?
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
