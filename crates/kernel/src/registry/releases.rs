use proto::error::IoOp;
use proto::plugin::{
    Choice, EntryScope, GrantAdditions, Inspection, PluginInfo, PluginRevoked, PluginState,
    PluginUpdate, PluginUpdatesResult, RepositoryFailure, RepositoryInfo, RepositoryPreview,
    UpdateInspection,
};

use super::dependencies::Plan;
use super::{find, Kind, Plugins};
use crate::error::PluginError;
use crate::grant;
use crate::install::{Package, Source};
use crate::trust::{
    is_newer, pinned, same_key, Fetched, Hplugin, Link, Listing, Release, Repository, Signer,
    TrustError,
};

fn repository_info(repository: &Repository, signer: &str) -> RepositoryInfo {
    RepositoryInfo {
        id: repository.id.clone(),
        url: repository.url.clone(),
        signer: signer.to_owned(),
    }
}

pub(super) async fn blocking<T: Send + 'static>(
    operation: IoOp,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, PluginError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| PluginError::io(operation, error))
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

    pub async fn inspect_release(
        &self,
        repository: &str,
        id: &str,
        version: Option<&str>,
    ) -> Result<Inspection, PluginError> {
        let (package, source) = self.release(repository, id, version).await?;
        Ok(self.plan(&package, &source).await?.inspection)
    }

    pub async fn install_release(
        &self,
        repository: &str,
        id: &str,
        version: Option<&str>,
        approved: &str,
        choice: Choice,
    ) -> Result<PluginInfo, PluginError> {
        let (package, source) = self.release(repository, id, version).await?;
        self.install_package(package, approved, source, choice)
            .await
    }

    /// Disables an installed version a fetched index revokes.
    pub async fn check_updates(&self) -> PluginUpdatesResult {
        let listed = match self.repositories.list() {
            Ok(listed) => listed,
            Err(error) => {
                tracing::error!(%error, "repositories not checked");
                return PluginUpdatesResult::default();
            }
        };
        let mut result = PluginUpdatesResult::default();
        for (repository, fetched) in self.fetch_all(listed).await {
            let fetched = match fetched {
                Ok(fetched) => self.accept(&repository, fetched).await,
                Err(error) => Err(error),
            };
            let (fetched, revoked) = match fetched {
                Ok(accepted) => accepted,
                Err(error) => {
                    tracing::warn!(repository = repository.id, %error, "repository not checked");
                    result.failed.push(RepositoryFailure {
                        repository: repository.id,
                        detail: error.to_string(),
                    });
                    continue;
                }
            };
            result.revoked.extend(revoked);
            for (id, installed) in self.installed_from(&repository) {
                let newer = fetched
                    .index
                    .latest(&id)
                    .map(|(_, release)| release)
                    .filter(|release| is_newer(&release.version, &installed));
                if let Some(release) = newer {
                    result.updates.push(PluginUpdate {
                        id,
                        repository: repository.id.clone(),
                        installed,
                        available: release.version.clone(),
                    });
                }
            }
        }
        result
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

    pub async fn inspect_update(&self, id: &str) -> Result<UpdateInspection, PluginError> {
        let update = self.prepare_update(id).await?;
        Ok(UpdateInspection {
            installed: update.installed,
            inspection: update.plan.inspection,
            widened: update.added.widens() || update.members,
            added: update.added,
        })
    }

    /// Applies only if the update still derives `approved`; a widened update is never
    /// applied on its own. What it newly needs is removed again if the update fails.
    pub async fn update(
        &self,
        id: &str,
        approved: &str,
        scope: Option<EntryScope>,
    ) -> Result<PluginInfo, PluginError> {
        let update = self.prepare_update(id).await?;
        if update.plan.inspection.approval_digest != approved {
            return Err(PluginError::Changed(id.to_owned()));
        }
        let _changing = self.changing().await;
        self.still_holds(&update.plan, true)?;
        let Plan {
            inspection,
            own,
            members,
        } = update.plan;
        self.with_members(
            members,
            (&inspection.id, &own),
            self.replace(update.package, &inspection, &own, update.source, scope),
        )
        .await
    }

    async fn prepare_update(&self, id: &str) -> Result<Update, PluginError> {
        let (installed, source) = {
            let slots = self.slots();
            match &slots[find(&slots, id)?].kind {
                Kind::Guest(guest) if guest.source != Source::Dev => {
                    (guest.version.clone(), guest.source.clone())
                }
                _ => return Err(PluginError::NotFromRepository(id.to_owned())),
            }
        };
        let Source::Repository {
            repository: from,
            author,
            ..
        } = &source
        else {
            return Err(PluginError::NotFromRepository(id.to_owned()));
        };
        let pinned = self.repository(from)?;
        if !source.vouched_by(&pinned) {
            return Err(TrustError::RepositoryKey(from.clone()).into());
        }
        let (fetched, _) = self.fetch(&pinned).await?;
        let (listing, release) = fetched
            .index
            .latest(id)
            .filter(|(_, release)| is_newer(&release.version, &installed))
            .ok_or_else(|| PluginError::UpToDate(id.to_owned()))?;
        if !same_key(&listing.author, author) {
            return Err(TrustError::AuthorKey(id.to_owned()).into());
        }
        let package = download(&fetched, listing, release, &Signer::parse(author)?).await?;
        let plan = self.plan(&package, &source).await?;
        self.accepted(id, &plan.inspection.version)?;
        let approved = self.store.record(id).unwrap_or_default().grant;
        Ok(Update {
            installed,
            added: grant::additions(&approved, &plan.inspection.grant),
            members: !plan.members.is_empty(),
            package,
            plan,
            source,
        })
    }

    pub(super) fn repository(&self, id: &str) -> Result<Repository, PluginError> {
        self.repositories
            .get(id)
            .map_err(PluginError::Load)?
            .ok_or_else(|| PluginError::UnknownRepository(id.to_owned()))
    }

    async fn release(
        &self,
        repository: &str,
        id: &str,
        version: Option<&str>,
    ) -> Result<(Package, Source), PluginError> {
        let pinned = self.repository(repository)?;
        let (fetched, _) = self.fetch(&pinned).await?;
        let (listing, release) = match version {
            Some(version) => fetched.index.release(id, version),
            None => fetched.index.latest(id),
        }
        .ok_or_else(|| PluginError::NoRelease {
            repository: repository.to_owned(),
            id: id.to_owned(),
        })?;
        let author = Signer::parse(&listing.author)?;
        let package = download(&fetched, listing, release, &author).await?;
        let source = Source::Repository {
            repository: repository.to_owned(),
            repository_key: pinned.key,
            author: author.key().to_owned(),
        };
        Ok((package, source))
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

    fn installed_from(&self, repository: &Repository) -> Vec<(String, String)> {
        self.slots()
            .iter()
            .filter_map(|slot| match &slot.kind {
                Kind::Guest(guest) if guest.source.vouched_by(repository) => {
                    Some((guest.id.clone(), guest.version.clone()))
                }
                _ => None,
            })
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

struct Update {
    installed: String,
    added: GrantAdditions,
    members: bool,
    package: Package,
    plan: Plan,
    source: Source,
}

pub(super) async fn download(
    fetched: &Fetched,
    listing: &Listing,
    release: &Release,
    author: &Signer,
) -> Result<Package, PluginError> {
    let bytes = fetched.archive(release).await?;
    let (id, version, author) = (listing.id.clone(), release.version.clone(), author.clone());
    blocking(IoOp::Read, move || {
        let archive = Hplugin::read(&bytes)?;
        archive.verify(&author, &id, &version)?;
        let package = Package::new(
            archive.manifest,
            archive.wasm,
            archive.icon,
            archive.readme,
            archive.bundle,
        )?;
        if package.manifest.id != id || package.manifest.version != version {
            return Err(PluginError::Trust(TrustError::Malformed(format!(
                "the package says it is '{}' {}, the index lists '{id}' {version}",
                package.manifest.id, package.manifest.version
            ))));
        }
        Ok(package)
    })
    .await?
}
