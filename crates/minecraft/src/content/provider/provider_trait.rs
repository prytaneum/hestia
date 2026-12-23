use async_trait::async_trait;
use common::pagination::Paginated;

use super::{Category, Project, ProjectDetails, ProviderId, SearchQuery, Sort, Target, Version};
use crate::content::files::Hashes;
use crate::content::{ContentError, ContentKind, Source};

#[async_trait]
pub(crate) trait Provider: Send + Sync {
    fn id(&self) -> ProviderId;

    fn kinds(&self) -> &'static [ContentKind];

    fn sorts(&self) -> &'static [Sort];

    fn environment(&self) -> bool {
        false
    }

    async fn available(&self) -> bool {
        true
    }

    async fn categories(&self, kind: ContentKind) -> Result<Vec<Category>, ContentError>;

    async fn details(&self, project: &str) -> Result<ProjectDetails, ContentError>;

    async fn search(&self, query: &SearchQuery) -> Result<Paginated<Project>, ContentError>;

    async fn projects(&self, ids: &[String]) -> Result<Vec<Project>, ContentError>;

    async fn versions(
        &self,
        project: &str,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<Version>, ContentError>;

    async fn version(&self, project: Option<&str>, id: &str) -> Result<Version, ContentError>;

    async fn identify(&self, files: &[Hashes]) -> Result<Vec<(String, Version)>, ContentError>;

    async fn updates(
        &self,
        installed: &[(String, Source)],
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<(String, Version)>, ContentError>;
}
