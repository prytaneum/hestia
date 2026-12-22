use std::fs;

use super::Progress;
use super::copy::copy_tree;
use super::stats::{size, stats};
use super::strategy::Strategy;
use crate::fs::{exists, remove};
use crate::{Layout, StorageError};

pub fn relocate(
    from: &Layout,
    to: &Layout,
    on_progress: impl FnMut(Progress),
) -> Result<(), StorageError> {
    fs::create_dir_all(to.root()).map_err(StorageError::io(to.root()))?;
    let strategy = Strategy::detect(from.root(), to.root())?;
    tracing::info!(?strategy, "relocation strategy selected");
    relocate_with(from, to, strategy, on_progress)
}

fn relocate_with(
    from: &Layout,
    to: &Layout,
    strategy: Strategy,
    mut on_progress: impl FnMut(Progress),
) -> Result<(), StorageError> {
    let mut progress = Progress {
        done: 0,
        total: size(from)?,
    };
    on_progress(progress);
    tracing::info!(total_bytes = progress.total, "relocating home");

    for (src, dst) in from.owned().zip(to.owned()) {
        if !exists(&src)? {
            continue;
        }
        remove(&dst)?;
        tracing::debug!(src = %src.display(), dst = %dst.display(), "relocating entry");

        match strategy {
            Strategy::Rename => {
                let bytes = stats(&src)?.bytes;
                common::fs::rename(&src, &dst).map_err(StorageError::io(&src))?;
                progress.done += bytes;
                on_progress(progress);
            }
            Strategy::Copy => {
                copy_tree(&src, &dst, &mut |bytes| {
                    progress.done += bytes;
                    on_progress(progress);
                })?;
                if stats(&src)? != stats(&dst)? {
                    return Err(StorageError::Verification(dst));
                }
            }
        }
    }
    Ok(())
}
