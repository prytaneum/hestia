use std::path::{Component, Path};
use std::sync::Arc;

use anyhow::{bail, Result};
use async_trait::async_trait;
use kernel::content::SourceDecl;
use kernel::vetting::Policy;
use kernel::Provider;
use proto::content::{
    ContentKind, ContentProject, ContentVersion, SearchQuery, SearchResult, VersionQuery,
};
use proto::error::ErrorInfo;
use proto::minecraft::Edition;

use crate::content::provider::{ContentProvider, UrlRef};

pub(super) struct Hosted {
    provider: Provider,
    id: String,
    name: String,
    kinds: Vec<ContentKind>,
    editions: Vec<Edition>,
}

impl Hosted {
    pub(super) fn new(provider: Provider, decl: SourceDecl) -> Self {
        Hosted {
            id: format!("{}.{}", provider.plugin(), decl.id),
            provider,
            name: decl.name,
            kinds: decl.kinds,
            editions: decl.editions,
        }
    }

    fn project_of(&self, mut project: ContentProject) -> ContentProject {
        project.source = self.id.clone();
        project
    }

    fn version_of(&self, mut version: ContentVersion) -> Result<ContentVersion> {
        version.source = self.id.clone();
        for file in &version.files {
            if !is_file_name(&file.artifact.filename) {
                bail!(
                    "{} names the file '{}', which is not a plain file name",
                    self.id,
                    file.artifact.filename
                );
            }
        }
        Ok(version)
    }
}

// A plugin names the file, so it must be one normal path component or it could step out of the entry.
pub(super) fn is_file_name(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(part)), None) if part == name && !name.contains(['/', '\\'])
    )
}

#[async_trait]
impl ContentProvider for Hosted {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn kinds(&self) -> Vec<ContentKind> {
        self.kinds.clone()
    }

    fn editions(&self) -> Vec<Edition> {
        self.editions.clone()
    }

    fn download_policy(&self) -> Arc<Policy> {
        self.provider.policy()
    }

    async fn parse_url(&self, url: &str) -> Option<UrlRef> {
        match self.provider.resolve_url(url).await {
            Ok(found) => found.map(|found| UrlRef {
                project: found.project,
                version: found.version,
                kind: found.kind,
            }),
            Err(error) => {
                tracing::debug!(source = %self.id, %error, "a page URL was not recognised");
                None
            }
        }
    }

    async fn search(&self, query: &SearchQuery) -> Result<SearchResult> {
        let mut result = self.provider.search(query).await.map_err(ErrorInfo::from)?;
        result.hits = result
            .hits
            .into_iter()
            .map(|hit| self.project_of(hit))
            .collect();
        Ok(result)
    }

    async fn project(&self, project: &str, kind: Option<ContentKind>) -> Result<ContentProject> {
        let found = self
            .provider
            .project(project, kind)
            .await
            .map_err(ErrorInfo::from)?;
        Ok(self.project_of(found))
    }

    async fn versions(&self, query: &VersionQuery) -> Result<Vec<ContentVersion>> {
        self.provider
            .content_versions(query)
            .await
            .map_err(ErrorInfo::from)?
            .into_iter()
            .map(|version| self.version_of(version))
            .collect()
    }
}
