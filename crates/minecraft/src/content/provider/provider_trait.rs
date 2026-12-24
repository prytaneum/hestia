use std::collections::HashSet;

use async_trait::async_trait;
use common::pagination::Paginated;

use super::{
    ApiKey, Category, PackFile, PackManifest, PackReference, Project, ProjectDetails, ProviderId,
    SearchQuery, Sort, Target, Version,
};
use crate::content::hash::HashKind;
use crate::content::{ContentError, ContentKind, Source};
use crate::game::Side;

#[async_trait]
pub(crate) trait Provider: Send + Sync {
    fn id(&self) -> ProviderId;

    fn name(&self) -> &str;

    fn kinds(&self) -> &[ContentKind];

    fn sorts(&self) -> &[Sort];

    fn key(&self) -> Option<&ApiKey> {
        None
    }

    async fn check_key(&self, _key: &str) -> Result<(), ContentError> {
        Ok(())
    }

    fn environment(&self) -> bool {
        false
    }

    async fn available(&self) -> bool {
        match self.key() {
            Some(key) => matches!(key.resolve().await, Ok(Some(_))),
            None => true,
        }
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

    fn hash(&self) -> HashKind;

    async fn identify(&self, hashes: &[String]) -> Result<Vec<(String, Version)>, ContentError>;

    async fn updates(
        &self,
        installed: &[(String, Source)],
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<(String, Version)>, ContentError>;

    fn pack_index(&self) -> Option<&str> {
        None
    }

    fn read_pack(&self, _index: &[u8], _side: Side) -> Result<PackManifest, ContentError> {
        Err(ContentError::Unsupported {
            provider: self.name().to_owned(),
            kind: ContentKind::Modpack,
        })
    }

    async fn pack_files(&self, _files: &[PackReference]) -> Result<Vec<PackFile>, ContentError> {
        Err(ContentError::Unsupported {
            provider: self.name().to_owned(),
            kind: ContentKind::Modpack,
        })
    }

    async fn client_only(&self, _sha1: &[&str]) -> Result<HashSet<String>, ContentError> {
        Ok(HashSet::new())
    }
}
