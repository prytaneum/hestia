use std::path::{Path, PathBuf};

use async_trait::async_trait;

use super::Candidate;
use crate::instance::InstanceError;

#[async_trait]
pub(crate) trait Importer: Send + Sync {
    fn id(&self) -> &str;

    fn name(&self) -> &str;

    fn roots(&self) -> Vec<PathBuf>;

    async fn scan(&self, root: &Path) -> Result<Vec<Candidate>, InstanceError>;
}
