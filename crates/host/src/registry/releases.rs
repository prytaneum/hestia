//! Installing and updating what a repository lists.

use proto::plugin::{
    Choice, EntryScope, GrantAdditions, Inspection, PluginInfo, PluginUpdate, PluginUpdatesResult,
    RepositoryFailure, UpdateInspection,
};

use super::dependencies::Plan;
use super::{blocking, Plugins};
use crate::error::PluginError;
use crate::install::{Package, Source};
use crate::trust::Fetched;
use kernel::{grant, is_newer, same_key, Hplugin, Listing, Release, Signer, TrustError};
use proto::error::IoOp;

struct Update {
    installed: String,
    added: GrantAdditions,
    members: bool,
    package: Package,
    plan: Plan,
    source: Source,
}

impl Plugins {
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
        let guest = self.listed(id).map_err(|error| match error {
            PluginError::Builtin(id) => PluginError::NotFromRepository(id),
            other => other,
        })?;
        let (installed, source) = (guest.version.clone(), guest.source.clone());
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
