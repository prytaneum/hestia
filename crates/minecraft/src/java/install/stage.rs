use std::path::{Path, PathBuf};

use common::download::{Downloader, Progress};

use super::{InstallPlan, extract, files};
use crate::java::{JavaError, Vendor};

pub(super) async fn stage(
    dir: &Path,
    vendor: Vendor,
    plan: InstallPlan,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), JavaError> {
    match plan {
        InstallPlan::Files(tree) => files::stage(dir, vendor, tree, downloader, on_progress).await,
        InstallPlan::Archive(archive) => {
            extract::stage(dir, archive, downloader, on_progress).await
        }
    }
}

pub(super) fn staging_dir(staging: &Path, label: &str, id: &str) -> PathBuf {
    staging.join(format!("java-{label}-{id}-{}", uuid::Uuid::new_v4()))
}
