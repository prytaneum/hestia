use async_trait::async_trait;

use super::archive::Archive;
use super::context::ExportContext;
use crate::instance::InstanceError;

#[async_trait]
pub(crate) trait Exporter: Send + Sync {
    fn id(&self) -> &str;

    fn name(&self) -> &str;

    fn extension(&self) -> &str;

    fn versioned(&self) -> bool {
        false
    }

    async fn plan(&self, context: &ExportContext<'_>) -> Result<Archive, InstanceError>;
}
