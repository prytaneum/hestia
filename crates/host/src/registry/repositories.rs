//! The repositories the user added: pinning their keys, fetching their indexes and acting on
//! what a verified index revokes.

use proto::error::IoOp;
use proto::plugin::{PluginRevoked, PluginState, RepositoryInfo, RepositoryPreview};

use super::{blocking, find, Plugins};
use crate::error::PluginError;
use crate::trust::{pinned, Fetched, Repository};
use kernel::{same_key, Link, Signer, TrustError};

fn repository_info(repository: &Repository, signer: &str) -> RepositoryInfo {
    RepositoryInfo {
        id: repository.id.clone(),
        url: repository.url.clone(),
        signer: signer.to_owned(),
    }
}

impl Plugins {
    pub fn repositories(&self) -> Vec<RepositoryInfo> {
        let listed = self.repositories.list().unwrap_or_else(|error| {
            tracing::error!(%error, "repositories not listed");
            Vec::new()
        });
        listed
            .iter()
            .map(|repository| {
                let signer = repository.signer(&self.official).map(|s| s.fingerprint());
                repository_info(repository, &signer.unwrap_or_default())
            })
            .collect()
    }

    /// A key that stands for Hestia is refused: only Hestia's own repository may use it.
    async fn first(&self, link: &str) -> Result<(Link, Fetched, Signer), PluginError> {
        let link = Link::parse(link)?;
        if let Some(key) = &link.key {
            pinned(key.key(), &self.official)?;
        }
        let (fetched, signer) = Fetched::first(&link, self.policy_for).await?;
        pinned(signer.key(), &self.official)?;
        Ok((link, fetched, signer))
    }

    pub async fn inspect_repository(&self, link: &str) -> Result<RepositoryPreview, PluginError> {
        let (link, fetched, signer) = self.first(link).await?;
        Ok(RepositoryPreview {
            id: fetched.index.repository.clone(),
            signer: signer.fingerprint(),
            verified: link.key.is_some(),
            plugins: u32::try_from(fetched.index.plugins.len()).unwrap_or(u32::MAX),
            url: link.url,
        })
    }

    /// `accepted` is the signer of the preview the user saw, so a key swapped in between is
    /// refused rather than pinned.
    pub async fn add_repository(
        &self,
        link: &str,
        accepted: &str,
    ) -> Result<RepositoryInfo, PluginError> {
        let (link, fetched, signer) = self.first(link).await?;
        if !signer.fingerprint().eq_ignore_ascii_case(accepted.trim()) {
            return Err(TrustError::Unaccepted.into());
        }
        let repository = Repository {
            id: fetched.index.repository.clone(),
            url: link.url,
            key: signer.key().to_owned(),
            sequence: fetched.index.sequence,
        };
        let _changing = self.changing().await;
        if self
            .repositories
            .get(&repository.id)
            .map_err(PluginError::Load)?
            .is_some()
        {
            return Err(PluginError::RepositoryExists(repository.id));
        }
        let (repositories, added) = (self.repositories.clone(), repository.clone());
        blocking(IoOp::Write, move || repositories.put(added))
            .await?
            .map_err(PluginError::Save)?;
        self.keep(&repository, &fetched).await;
        tracing::info!(
            repository = repository.id,
            signer = signer.fingerprint(),
            verified = link.key.is_some(),
            "repository added"
        );
        Ok(repository_info(&repository, &signer.fingerprint()))
    }

    pub async fn remove_repository(&self, id: &str) -> Result<(), PluginError> {
        let _changing = self.changing().await;
        let (repositories, indexes, owned) = (
            self.repositories.clone(),
            self.indexes.clone(),
            id.to_owned(),
        );
        let removed = blocking(IoOp::Write, move || {
            let removed = repositories.remove(&owned);
            if matches!(removed, Ok(true)) {
                if let Err(error) = indexes.remove(&owned) {
                    tracing::error!(repository = owned, %error, "stored index not deleted");
                }
            }
            removed
        })
        .await?
        .map_err(PluginError::Save)?;
        self.forget(id);
        match removed {
            true => Ok(()),
            false => Err(PluginError::UnknownRepository(id.to_owned())),
        }
    }

    async fn keep(&self, repository: &Repository, fetched: &Fetched) {
        self.remember(repository, &fetched.index);
        let repository = repository.id.as_str();
        let (indexes, owned) = (self.indexes.clone(), repository.to_owned());
        let (body, signature) = fetched.signed_copy();
        let (body, signature) = (body.to_vec(), signature.to_owned());
        let kept = blocking(IoOp::Write, move || indexes.put(&owned, &body, &signature)).await;
        if let Err(error) = kept.and_then(|put| put.map_err(|e| PluginError::io(IoOp::Write, e))) {
            tracing::warn!(repository, %error, "index not kept");
        }
    }

    pub(super) async fn fetch_all(
        &self,
        listed: Vec<Repository>,
    ) -> Vec<(Repository, Result<Fetched, PluginError>)> {
        let mut fetches = Vec::new();
        for repository in listed {
            let (asked, policy_for) = (repository.clone(), self.policy_for);
            let signer = repository.signer(&self.official);
            let fetch =
                tokio::spawn(async move { Fetched::index(&asked, &signer?, policy_for).await });
            fetches.push((repository, fetch));
        }
        let mut fetched = Vec::new();
        for (repository, fetch) in fetches {
            let result = match fetch.await {
                Ok(result) => result.map_err(PluginError::from),
                Err(error) => Err(PluginError::io(IoOp::Read, error)),
            };
            fetched.push((repository, result));
        }
        fetched
    }

    pub(super) fn repository(&self, id: &str) -> Result<Repository, PluginError> {
        self.repositories
            .get(id)
            .map_err(PluginError::Load)?
            .ok_or_else(|| PluginError::UnknownRepository(id.to_owned()))
    }

    pub(super) async fn fetch(
        &self,
        repository: &Repository,
    ) -> Result<(Fetched, Vec<PluginRevoked>), PluginError> {
        let signer = repository.signer(&self.official)?;
        let fetched = Fetched::index(repository, &signer, self.policy_for).await?;
        self.accept(repository, fetched).await
    }

    pub(super) async fn accept(
        &self,
        repository: &Repository,
        fetched: Fetched,
    ) -> Result<(Fetched, Vec<PluginRevoked>), PluginError> {
        let _changing = self.changing().await;
        let known = self.repository(&repository.id)?;
        if !same_key(&known.key, &repository.key) {
            return Err(TrustError::RepositoryKey(repository.id.clone()).into());
        }
        let newest = fetched.index.sequence >= known.sequence;
        if fetched.index.sequence > known.sequence {
            let repositories = self.repositories.clone();
            let seen = Repository {
                sequence: fetched.index.sequence,
                ..known
            };
            blocking(IoOp::Write, move || repositories.put(seen))
                .await?
                .map_err(PluginError::Save)?;
        }
        if newest {
            self.keep(repository, &fetched).await;
        }
        let revoked = self.revoke_listed(repository, &fetched).await?;
        Ok((fetched, revoked))
    }

    pub(super) fn installed_from(&self, repository: &Repository) -> Vec<(String, String)> {
        self.guests(|guest, _| guest.source.vouched_by(repository))
            .iter()
            .map(|guest| (guest.id.clone(), guest.version.clone()))
            .collect()
    }

    async fn revoke_listed(
        &self,
        repository: &Repository,
        fetched: &Fetched,
    ) -> Result<Vec<PluginRevoked>, PluginError> {
        let listed: Vec<PluginRevoked> = self
            .installed_from(repository)
            .into_iter()
            .filter_map(|(id, version)| {
                let revocation = fetched.index.revocation(&id, &version)?;
                Some(PluginRevoked {
                    id,
                    version,
                    repository: repository.id.clone(),
                    reason: revocation.reason.clone(),
                })
            })
            .collect();
        if listed.is_empty() {
            return Ok(listed);
        }
        let (store, marks) = (self.store.clone(), listed.clone());
        let done = blocking(IoOp::Write, move || {
            marks
                .into_iter()
                .filter(|revoked| match store.amend(&revoked.id, |record| record.revoked = Some(revoked.reason.clone())) {
                    Ok(()) => true,
                    Err(error) => {
                        tracing::error!(plugin = revoked.id, %error, "cannot record the revocation");
                        false
                    }
                })
                .collect::<Vec<_>>()
        })
        .await?;
        let mut slots = self.slots();
        for revoked in &done {
            tracing::warn!(
                plugin = revoked.id,
                version = revoked.version,
                repository = revoked.repository,
                "installed version revoked"
            );
            if let Ok(index) = find(&slots, &revoked.id) {
                if slots[index].state == PluginState::Enabled {
                    slots[index].state = PluginState::Failed;
                }
            }
        }
        Ok(done)
    }
}
