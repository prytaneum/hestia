use proto::error::IoOp;
use proto::plugin::PluginReadme;

use std::collections::HashMap;
use std::sync::{Arc, MutexGuard};

use reqwest::Url;

use super::releases::blocking;
use super::Plugins;
use crate::error::{PackageError, PluginError};
use crate::readme::Readme;
use crate::trust::{listed_file, Index, Listing, ListingFile, Repository, TrustError};
use crate::vetting::Policy;

/// What a repository's signed index says a listing's file is, and the only hosts it may be
/// fetched from: the index's own and the `hosts` it names, always held to `sha256`.
pub struct ListedFile {
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub policy: Policy,
}

pub(super) struct Accepted {
    url: String,
    index: Index,
}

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

    /// A file of a listing in the last accepted index, or after a restart the stored copy of
    /// it re-verified under the pinned key, so it answers offline. It names a file to fetch and
    /// the policy to fetch it under, and authorises nothing else.
    async fn listing_file(
        &self,
        repository: &str,
        id: &str,
        file: fn(&Listing) -> Option<&ListingFile>,
    ) -> Result<Option<ListedFile>, PluginError> {
        let accepted = match self.last_accepted(repository) {
            Some(accepted) => accepted,
            None => match self.load_accepted(repository).await? {
                Some(accepted) => accepted,
                None => return Ok(None),
            },
        };
        let Some(found) = accepted.index.listing(id).and_then(file) else {
            return Ok(None);
        };
        let index_url = Url::parse(&accepted.url)
            .map_err(|_| TrustError::Fetch("the repository URL is not valid".into()))?;
        let policy = (self.policy_for)(&index_url, &accepted.index.hosts, false)?;
        let url = match self.loopback {
            true => plain_loopback(&found.url),
            false => found.url.clone(),
        };
        Ok(Some(ListedFile {
            url,
            size: found.size,
            sha256: found.sha256.clone(),
            policy,
        }))
    }

    pub async fn listing_icon(
        &self,
        repository: &str,
        id: &str,
    ) -> Result<ListedFile, PluginError> {
        self.listing_file(repository, id, |listing| listing.icon.as_ref())
            .await?
            .ok_or_else(|| PluginError::NoIcon {
                repository: repository.to_owned(),
                id: id.to_owned(),
            })
    }

    /// `None` when the listing names no readme.
    pub async fn listing_readme(
        &self,
        repository: &str,
        id: &str,
    ) -> Result<PluginReadme, PluginError> {
        let Some(file) = self
            .listing_file(repository, id, |listing| listing.readme.as_ref())
            .await?
        else {
            return Ok(PluginReadme::default());
        };
        let bytes = listed_file(&file.policy, &file.url, file.size, &file.sha256).await?;
        let readme = Readme::new(bytes).map_err(PackageError::from)?;
        Ok(PluginReadme {
            text: Some(readme.text().to_owned()),
        })
    }
}
