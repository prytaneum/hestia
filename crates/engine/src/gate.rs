use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use kernel::content::{Candidate, InstallCheck};
use kernel::vetting::Policy;
use proto::content::ContentKind;
use proto::error::{EntryKind, EntryTarget, ErrorInfo};
use proto::warning::WarningInfo;

use crate::cancel::Job;

/// What stands between a content job and the entry's files. The plugins' hook runs for every caller,
/// a person's included; only [`InstallGate::direct_policy`] differs by caller.
#[async_trait]
pub trait InstallGate: Send + Sync {
    /// Asked once, after the job resolved everything it will write and before it writes any of
    /// it. The warnings of the plugins that let it go ahead come back; an error stops the job.
    async fn permit(&self, check: InstallCheck) -> Result<Vec<WarningInfo>, ErrorInfo>;

    /// The hosts a direct URL that no content source recognises may be fetched from: a calling
    /// plugin's granted ones, or `None` for a person, who may name any public host.
    fn direct_policy(&self) -> Option<Arc<Policy>>;
}

pub(crate) async fn permit(
    job: &Job<'_>,
    entry: (EntryKind, &str),
    kind: ContentKind,
    items: Vec<Candidate>,
) -> Result<Vec<WarningInfo>> {
    let Some(gate) = job.gate() else {
        return Ok(Vec::new());
    };
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let check = InstallCheck {
        entry: EntryTarget::new(entry.0, entry.1),
        kind,
        items,
    };
    gate.permit(check).await.map_err(Into::into)
}
