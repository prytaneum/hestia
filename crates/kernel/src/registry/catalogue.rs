use proto::error::IoOp;
use proto::plugin::{Catalogue, CatalogueEntry, RepositoryFailure};

use super::releases::blocking;
use super::Plugins;
use crate::error::PluginError;
use crate::trust::{Index, Repository, Signer};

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
    /// fetched is answered from its stored index, for display only.
    pub async fn browse(&self) -> Catalogue {
        let listed = match self.repositories.list() {
            Ok(listed) => listed,
            Err(error) => {
                tracing::error!(%error, "repositories not browsed");
                return Catalogue::default();
            }
        };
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
                Err(error) => fail(&repository, &error, &mut catalogue),
            }
        }
        catalogue
    }

    async fn stored(
        &self,
        repository: &Repository,
        unfetched: PluginError,
        catalogue: &mut Catalogue,
    ) {
        let signer = repository.signer(&self.official);
        let (indexes, asked) = (self.indexes.clone(), repository.clone());
        let loaded = blocking(IoOp::Read, move || indexes.load(&asked, &signer?)).await;
        match loaded {
            Ok(Ok(Some(index))) => {
                tracing::warn!(repository = repository.id, error = %unfetched, "catalogue answered from the stored index");
                catalogue.entries.extend(entries(&repository.id, &index));
                catalogue.stale.push(repository.id.clone());
            }
            _ => fail(repository, &unfetched, catalogue),
        }
    }
}

fn fail(repository: &Repository, error: &PluginError, catalogue: &mut Catalogue) {
    tracing::warn!(repository = repository.id, %error, "repository not browsed");
    catalogue.failed.push(RepositoryFailure {
        repository: repository.id.clone(),
        detail: error.to_string(),
    });
}
