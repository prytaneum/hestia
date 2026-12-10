//! The host opens the archive and vets every answer; a provider never touches
//! the filesystem.

use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use kernel::vetting::Policy;
use proto::provider::pack::{PackInfo, PackRead, PackWritten, WriteQuery};
use proto::warning::WarningInfo;

use crate::archive::Reader;
use minecraft::loaders::Loaders;

pub struct Vetted {
    pub read: PackRead,
    pub warnings: Vec<WarningInfo>,
}

#[async_trait]
pub trait PackProvider: Send + Sync {
    fn id(&self) -> &str;

    fn info(&self) -> &PackInfo;

    fn policy(&self) -> Arc<Policy>;

    /// `None` unless the archive holds every declared member.
    fn root_of(&self, names: &[String]) -> Option<String>;

    async fn claims(&self, reader: &mut Reader, root: &str) -> bool;

    async fn read(&self, reader: &mut Reader, root: &str, loaders: &Loaders) -> Result<Vetted>;

    async fn write(&self, query: &WriteQuery) -> Result<PackWritten>;
}
