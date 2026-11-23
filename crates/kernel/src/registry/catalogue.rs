use proto::error::IoOp;
use proto::plugin::{Catalogue, CatalogueEntry, RepositoryFailure};

use super::releases::blocking;
use super::Plugins;
use crate::error::PluginError;
use crate::trust::{Index, Repository, Signer, TrustError};

fn entries<'a>(repository: &'a str, index: &'a Index) -> impl Iterator<Item = CatalogueEntry> + 'a {
    index.plugins.iter().filter_map(move |listing| {
        let (_, release) = index.latest(&listing.id)?;
        Some(CatalogueEntry {
            repository: repository.to_owned(),
            id: listing.id.clone(),
            name: listing.name.clone(),
            summary: listing.summary.clone(),
            author: Signer::parse(&listing.author).ok()?.fingerprint(),
            version: release.version.clone(),
            icon: listing.icon.is_some(),
        })
    })
}

impl Plugins {
    /// Disables an installed version a fetched index revokes. A repository that cannot be
    /// reached is answered from its stored index, for display only; one whose index fails
    /// verification is not.
    pub async fn browse(&self) -> Result<Catalogue, PluginError> {
        let listed = self.repositories.list().map_err(|error| {
            tracing::error!(%error, "repositories not browsed");
            PluginError::io(IoOp::Read, error)
        })?;
        let mut catalogue = Catalogue::default();
        for (repository, fetched) in self.fetch_all(listed).await {
            let fetched = match fetched {
                Ok(fetched) => self.accept(&repository, fetched).await,
                Err(error) => {
                    self.stored(&repository, error, &mut catalogue).await;
                    continue;
                }
            };
            match fetched {
                Ok((fetched, revoked)) => {
                    catalogue
                        .entries
                        .extend(entries(&repository.id, &fetched.index));
                    catalogue.revoked.extend(revoked);
                }
                Err(error) => fail(&repository.id, &error, &mut catalogue),
            }
        }
        Ok(catalogue)
    }

    // Only an index that could not be reached falls back to the stored copy: one that was
    // reached and refused must not be replaced by an older copy of what it refused.
    async fn stored(&self, listed: &Repository, unfetched: PluginError, catalogue: &mut Catalogue) {
        let unreachable = matches!(
            unfetched,
            PluginError::Trust(TrustError::Fetch(_)) | PluginError::Io { .. }
        );
        if !unreachable {
            return fail(&listed.id, &unfetched, catalogue);
        }
        let _changing = self.changing().await;
        let repository = match self.repository(&listed.id) {
            Ok(repository) => repository,
            Err(error) => return fail(&listed.id, &error, catalogue),
        };
        let signer = repository.signer(&self.official);
        let (indexes, asked) = (self.indexes.clone(), repository);
        let loaded = blocking(IoOp::Read, move || indexes.load(&asked, &signer?)).await;
        match loaded {
            Ok(Ok(Some(index))) => {
                tracing::warn!(repository = listed.id, error = %unfetched, "catalogue answered from the stored index");
                catalogue.entries.extend(entries(&listed.id, &index));
                catalogue.stale.push(listed.id.clone());
            }
            Ok(Ok(None)) => fail(&listed.id, &unfetched, catalogue),
            Ok(Err(error)) => {
                tracing::warn!(repository = listed.id, %error, "stored index not used");
                fail(&listed.id, &unfetched, catalogue);
            }
            Err(error) => {
                tracing::warn!(repository = listed.id, %error, "stored index not read");
                fail(&listed.id, &unfetched, catalogue);
            }
        }
    }
}

fn fail(repository: &str, error: &PluginError, catalogue: &mut Catalogue) {
    tracing::warn!(repository, %error, "repository not browsed");
    catalogue.failed.push(RepositoryFailure {
        repository: repository.to_owned(),
        detail: error.to_string(),
    });
}
