use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use proto::error::IoOp;
use proto::image::ImageFetchResult;
use proto::plugin::PluginIcon;

use std::collections::HashMap;
use std::sync::{Arc, MutexGuard};

use reqwest::Url;

use super::releases::blocking;
use super::Plugins;
use crate::error::{PackageError, PluginError};
use crate::icon::Icon;
use crate::trust::{Index, Repository, TrustError};
use crate::vetting::Policy;

/// What a repository's signed index says a listing's icon is, and the only hosts it may be
/// fetched from: the index's own and the `hosts` it names, always held to `sha256`.
pub struct ListedIcon {
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub policy: Policy,
}

pub(super) struct Accepted {
    url: String,
    index: Index,
}

// Test builds serve files over plain-http loopback, which an index's https URL cannot name.
fn plain_loopback(url: &str) -> String {
    let Ok(mut parsed) = Url::parse(url) else {
        return url.to_owned();
    };
    if parsed.scheme() == "https"
        && parsed.host_str() == Some("127.0.0.1")
        && parsed.set_scheme("http").is_ok()
    {
        return parsed.into();
    }
    url.to_owned()
}

impl Plugins {
    pub(super) fn remember(&self, repository: &Repository, index: &Index) -> Arc<Accepted> {
        let accepted = Arc::new(Accepted {
            url: repository.url.clone(),
            index: index.clone(),
        });
        self.accepted_map()
            .insert(repository.id.clone(), accepted.clone());
        accepted
    }

    pub(super) fn forget(&self, repository: &str) {
        self.accepted_map().remove(repository);
    }

    fn accepted_map(&self) -> MutexGuard<'_, HashMap<String, Arc<Accepted>>> {
        self.accepted.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn last_accepted(&self, repository: &str) -> Option<Arc<Accepted>> {
        self.accepted_map().get(repository).cloned()
    }

    // The stored copy is verified and, if it fails, deleted, so it is read only under `changes`,
    // which `accept` holds across its two writes.
    async fn load_accepted(&self, repository: &str) -> Result<Option<Arc<Accepted>>, PluginError> {
        let _changing = self.changing().await;
        if let Some(accepted) = self.last_accepted(repository) {
            return Ok(Some(accepted));
        }
        let pinned = self.repository(repository)?;
        let signer = pinned.signer(&self.official)?;
        let (indexes, asked) = (self.indexes.clone(), pinned.clone());
        let Some(index) = blocking(IoOp::Read, move || indexes.load(&asked, &signer)).await??
        else {
            return Ok(None);
        };
        Ok(Some(self.remember(&pinned, &index)))
    }

    /// Read from the last accepted index, or after a restart the stored copy of it re-verified
    /// under the pinned key, so it answers offline. It names an image to fetch and authorises
    /// nothing else.
    pub async fn listing_icon(
        &self,
        repository: &str,
        id: &str,
    ) -> Result<ListedIcon, PluginError> {
        let missing = || PluginError::NoIcon {
            repository: repository.to_owned(),
            id: id.to_owned(),
        };
        let accepted = match self.last_accepted(repository) {
            Some(accepted) => accepted,
            None => self.load_accepted(repository).await?.ok_or_else(missing)?,
        };
        let icon = accepted
            .index
            .listing(id)
            .and_then(|listing| listing.icon.as_ref())
            .ok_or_else(missing)?;
        let index_url = Url::parse(&accepted.url)
            .map_err(|_| TrustError::Fetch("the repository URL is not valid".into()))?;
        let policy = (self.policy_for)(&index_url, &accepted.index.hosts, false)?;
        let url = match self.loopback {
            true => plain_loopback(&icon.url),
            false => icon.url.clone(),
        };
        Ok(ListedIcon {
            url,
            size: icon.size,
            sha256: icon.sha256.clone(),
            policy,
        })
    }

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
