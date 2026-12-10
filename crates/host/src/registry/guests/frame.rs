use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use proto::error::IoOp;
use proto::image::ImageFetch;
use proto::plugin::{PluginState, PluginUiBundleResult, UiMessages};
use proto::Contract;
use tokio::sync::OwnedSemaphorePermit;
use tokio::time::interval;

use super::super::{find, Kind, Plugins};
use super::{Guest, Ui};
use crate::error::PluginError;
use crate::vetting::Policy;
use kernel::grant::FRAME;
use kernel::package::{is_page, Catalogue};

/// A third of the contract's timeout: the fetch itself takes up to half of it after the wait.
const IMAGE_WAIT: Duration = Duration::from_secs(ImageFetch::TIMEOUT.as_secs() / 3);
const RECHECK: Duration = Duration::from_millis(100);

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
            frame: holds_frame(&guest),
            pages: ui
                .assets
                .iter()
                .filter(|name| is_page(name))
                .cloned()
                .collect(),
            digest: ui.digest,
            messages: messages(catalogue, locale.unwrap_or_default()),
            fallback: messages(catalogue, catalogue.default_locale()),
        })
    }

    /// The entry script, once the bundle on disk hashes to the digest the plugin was loaded with
    /// and the frame was asked at.
    pub async fn ui_entry(&self, id: &str, digest: &str) -> Result<String, PluginError> {
        let (_, ui) = self.enabled_ui_at(id, digest)?;
        self.ui_member(id, &ui, &ui.entry)
            .await?
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or_else(|| PluginError::Changed(id.to_owned()))
    }

    /// A file of the package's `assets/` for an image the plugin draws, once the bundle on disk
    /// hashes to the digest the plugin was loaded with and the caller asked at. A path the package
    /// does not list is refused before the bundle is read, and a read waits for one of the plugin's
    /// UI slots (see [`Plugins::ui_slot`]).
    pub async fn ui_asset(
        &self,
        id: &str,
        digest: &str,
        path: &str,
    ) -> Result<Vec<u8>, PluginError> {
        let (_, ui) = self.enabled_ui_at(id, digest)?;
        if !path.starts_with("assets/") {
            return Err(PluginError::AssetPath(path.to_owned()));
        }
        if !ui.assets.contains(path) {
            return Err(PluginError::NoAsset(path.to_owned()));
        }
        let _slot = self.ui_slot(id, digest, false).await?;
        self.ui_member(id, &ui, path)
            .await?
            .ok_or_else(|| PluginError::NoAsset(path.to_owned()))
    }

    /// A file of `assets/` for a `Frame` document, as base64. Only a plugin that holds `ui:frame`
    /// has one, checked before anything is read.
    pub async fn ui_frame_asset(
        &self,
        id: &str,
        digest: &str,
        path: &str,
    ) -> Result<String, PluginError> {
        let (guest, _) = self.enabled_ui_at(id, digest)?;
        if !holds_frame(&guest) {
            tracing::debug!(
                plugin = id,
                "an asset was asked of a plugin without {FRAME}"
            );
            return Err(PluginError::NoFrame(id.to_owned()));
        }
        self.ui_asset(id, digest, path)
            .await
            .map(|bytes| BASE64.encode(bytes))
    }

    /// The hosts an enabled UI plugin was granted, for an image it draws, held with one of its long
    /// UI slots (see [`Plugins::ui_slot`]) until dropped.
    pub async fn ui_grant(&self, id: &str) -> Result<UiGrant, PluginError> {
        let (_, ui) = self.enabled_ui(id)?;
        let slot = self.ui_slot(id, &ui.digest, true).await?;
        let (guest, _) = self.enabled_ui_at(id, &ui.digest)?;
        Ok(UiGrant {
            policy: guest.reach.policy.clone(),
            _slot: slot,
        })
    }

    fn enabled_ui_at(&self, id: &str, digest: &str) -> Result<(Arc<Guest>, Ui), PluginError> {
        let (guest, ui) = self.enabled_ui(id)?;
        match ui.digest == digest {
            true => Ok((guest, ui)),
            false => Err(PluginError::Changed(id.to_owned())),
        }
    }

    /// Queues for the slot and rate an instant `plugin.ui.fetch` would be refused for, so a page
    /// of images draws them all. No lock is held while waiting, and a plugin that is disabled or
    /// updated meanwhile ends the wait, which gives its place back. Only a wait past
    /// [`IMAGE_WAIT`] answers `busy`.
    async fn ui_slot(
        &self,
        id: &str,
        digest: &str,
        long: bool,
    ) -> Result<OwnedSemaphorePermit, PluginError> {
        let wait = self.sandbox()?.wait_ui(id, long, IMAGE_WAIT);
        let mut wait = pin!(wait);
        let mut recheck = interval(RECHECK);
        loop {
            tokio::select! {
                slot = &mut wait => {
                    return slot.ok_or_else(|| PluginError::Busy(id.to_owned()));
                }
                _ = recheck.tick() => {
                    self.enabled_ui_at(id, digest)?;
                }
            }
        }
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

fn holds_frame(guest: &Guest) -> bool {
    guest.granted.iter().any(|name| name == FRAME)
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
