use std::path::{Path, PathBuf};

use common::download::Downloader;
use common::http::Client;
use common::pagination::Paginated;
use db::Database;

use super::identity::Index;
use super::provider::{
    Category, KeyStatus, Project, ProjectDetails, ProviderId, ProviderInfo, Providers, SearchQuery,
    Target, Version,
};
use super::{ContentError, ContentKind, Folder};

const INDEX: &str = "index";

#[derive(Debug, Clone)]
pub struct ContentPaths {
    pub cache: PathBuf,
    pub staging: PathBuf,
}

pub struct Content {
    pub(super) providers: Providers,
    pub(super) index: Index,
    pub(super) downloader: Downloader,
    pub(super) paths: ContentPaths,
}

impl Content {
    pub fn new(db: Database, http: Client, downloader: Downloader, paths: ContentPaths) -> Self {
        tracing::info!(cache = %paths.cache.display(), "content manager ready");
        Self {
            providers: Providers::new(http, db),
            index: Index::new(paths.cache.join(INDEX)),
            downloader,
            paths,
        }
    }

    pub async fn providers(&self) -> Vec<ProviderInfo> {
        self.providers.info().await
    }

    pub async fn search(&self, query: &SearchQuery) -> Result<Paginated<Project>, ContentError> {
        let provider = self.providers.ready(&query.provider).await?;
        if let Some(kind) = query
            .kinds
            .iter()
            .find(|kind| !provider.kinds().contains(kind))
        {
            return Err(ContentError::Unsupported {
                provider: query.provider.clone(),
                kind: *kind,
            });
        }
        provider.search(query).await
    }

    pub async fn project(&self, provider: &ProviderId, id: &str) -> Result<Project, ContentError> {
        self.providers
            .ready(provider)
            .await?
            .projects(&[id.to_owned()])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ContentError::NotFound(id.to_owned()))
    }

    pub async fn categories(
        &self,
        provider: &ProviderId,
        kind: ContentKind,
    ) -> Result<Vec<Category>, ContentError> {
        self.providers.ready(provider).await?.categories(kind).await
    }

    pub async fn details(
        &self,
        provider: &ProviderId,
        id: &str,
    ) -> Result<ProjectDetails, ContentError> {
        self.providers.ready(provider).await?.details(id).await
    }

    pub async fn versions(
        &self,
        provider: &ProviderId,
        project: &str,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<Version>, ContentError> {
        let mut versions = self
            .providers
            .ready(provider)
            .await?
            .versions(project, kind, target)
            .await?;
        versions.sort_by_key(|version| std::cmp::Reverse(version.published));
        Ok(versions)
    }

    pub async fn path(&self, root: &Path, folder: &Folder) -> Result<PathBuf, ContentError> {
        let dir = folder.resolve(root).await?;
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(ContentError::io(&dir))?;
        Ok(dir)
    }

    pub async fn curseforge_key(&self) -> Result<KeyStatus, ContentError> {
        self.providers.curseforge.key_status().await
    }

    pub async fn set_curseforge_key(&self, key: Option<&str>) -> Result<(), ContentError> {
        self.providers.curseforge.set_key(key).await
    }

    pub(super) fn staging(&self, label: &str) -> PathBuf {
        self.paths
            .staging
            .join(format!("content-{label}-{}", uuid::Uuid::new_v4()))
    }
}
