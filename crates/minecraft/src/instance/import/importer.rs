use std::path::{Path, PathBuf};

use async_trait::async_trait;

use super::Candidate;
use crate::instance::InstanceError;
use crate::loader::Loaders;

#[async_trait]
pub(crate) trait Importer: Send + Sync {
    fn id(&self) -> &str;

    fn name(&self) -> Option<&str>;

    fn roots(&self) -> Vec<PathBuf>;

    async fn scan(&self, root: &Path, loaders: &Loaders) -> Result<Vec<Candidate>, InstanceError>;
}
