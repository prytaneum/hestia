use std::io;
use std::path::{Path, PathBuf};

use common::download::Downloader;
use common::http::Client;
use common::pagination::Paginated;
use db::ContentSources;
use tokio::io::{AsyncRead, AsyncWriteExt};

use super::identity::Index;
use super::provider::{
    ApiKey, Category, KeyStatus, Project, ProjectDetails, Provider, ProviderId, ProviderInfo,
    Providers, SearchQuery, Target, Version,
};
use super::{ContentError, ContentKind, Location};
use crate::core::fs;

const INDEX: &str = "index";

#[derive(Debug, Clone)]
pub struct ContentPaths {
    pub cache: PathBuf,
    pub staging: PathBuf,
    pub keys: PathBuf,
}

pub struct Received {
    path: PathBuf,
}

impl Received {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub async fn discard(self) {
        if let Some(staging) = self.path.parent() {
            fs::discard(staging).await;
        }
    }
}

pub struct Content {
    pub(super) providers: Providers,
    pub(super) index: Index,
    pub(super) choices: ContentSources,
    pub(super) downloader: Downloader,
    pub(super) paths: ContentPaths,
}

impl Content {
    pub fn new(
        http: Client,
        downloader: Downloader,
        paths: ContentPaths,
        choices: ContentSources,
    ) -> Self {
        tracing::info!(cache = %paths.cache.display(), "content manager ready");
        Self {
            providers: Providers::new(http, &paths.keys),
            index: Index::new(paths.cache.join(INDEX)),
            choices,
            downloader,
            paths,
        }
    }

    pub async fn providers(&self) -> Result<Vec<ProviderInfo>, ContentError> {
        self.providers.info().await
    }

    pub fn provider(
        &self,
        requested: Option<ProviderId>,
        kind: ContentKind,
    ) -> Result<ProviderId, ContentError> {
        requested.map_or_else(|| self.providers.default_for(kind), Ok)
    }

    pub async fn search(&self, query: &SearchQuery) -> Result<Paginated<Project>, ContentError> {
        let provider = self.providers.ready(&query.provider).await?;
        if let Some(kind) = query
            .kinds
            .iter()
            .find(|kind| !provider.kinds().contains(kind))
        {
            return Err(ContentError::Unsupported {
                provider: provider.name().to_owned(),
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
        self.providers
            .ready(provider)
            .await?
            .details(id)
            .await
            .map_err(|error| error.missing(id))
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
            .await
            .map_err(|error| error.missing(project))?;
        versions.sort_by_key(|version| std::cmp::Reverse(version.published));
        Ok(versions)
    }

    pub async fn path(&self, location: Location) -> Result<PathBuf, ContentError> {
        tokio::fs::create_dir_all(&location.dir)
            .await
            .map_err(ContentError::io(&location.dir))?;
        Ok(location.dir)
    }

    pub async fn set_key(
        &self,
        provider: &ProviderId,
        key: Option<&str>,
    ) -> Result<KeyStatus, ContentError> {
        let provider = self.providers.find(provider)?;
        let stored = api_key(provider)?;
        let key = key.map(str::trim).filter(|key| !key.is_empty());
        if let Some(key) = key {
            provider.check_key(key).await?;
        }
        stored.store(key).await?;
        stored.status().await
    }

    pub async fn custom_key(&self, provider: &ProviderId) -> Result<String, ContentError> {
        let provider = self.providers.find(provider)?;
        api_key(provider)?
            .custom()
            .await?
            .ok_or_else(|| ContentError::MissingKey(provider.name().to_owned()))
    }

    #[tracing::instrument(skip(self, file))]
    pub async fn receive(
        &self,
        name: &str,
        mut file: impl AsyncRead + Unpin,
    ) -> Result<Received, ContentError> {
        if !fs::is_portable(name) {
            return Err(ContentError::InvalidName(name.to_owned()));
        }
        let received = Received {
            path: self.staging("upload").join(name),
        };
        if let Err(error) = write(&received.path, &mut file).await {
            let error = ContentError::io(&received.path)(error);
            received.discard().await;
            return Err(error);
        }
        Ok(received)
    }

    pub(crate) fn staging(&self, label: &str) -> PathBuf {
        self.paths
            .staging
            .join(format!("content-{label}-{}", uuid::Uuid::new_v4()))
    }
}

fn api_key(provider: &dyn Provider) -> Result<&ApiKey, ContentError> {
    provider
        .key()
        .ok_or_else(|| ContentError::KeyNotNeeded(provider.name().to_owned()))
}

async fn write(path: &Path, source: &mut (impl AsyncRead + Unpin)) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let mut file = tokio::fs::File::create(path).await?;
    tokio::io::copy(source, &mut file).await?;
    file.flush().await
}
