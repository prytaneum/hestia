use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use common::download::{Downloader, Job, Progress};
use flate2::read::GzDecoder;

use super::{Archive, ArchiveKind};
use crate::core::fs;
use crate::java::JavaError;

pub(super) async fn stage(
    dir: &Path,
    archive: Archive,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), JavaError> {
    let file = sibling(dir, archive.kind.extension());
    let unpacked = sibling(dir, "unpacked");
    let result = fetch_and_unpack(dir, &archive, &file, &unpacked, downloader, on_progress).await;

    if let Err(error) = tokio::fs::remove_file(&file).await
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(path = %file.display(), %error, "failed to remove downloaded archive");
    }
    fs::discard(&unpacked).await;
    result
}

async fn fetch_and_unpack(
    dir: &Path,
    archive: &Archive,
    file: &Path,
    unpacked: &Path,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), JavaError> {
    let mut job = Job::new(archive.url.clone(), file).checksum(archive.checksum.clone());
    job.size = archive.size;
    tracing::debug!(url = %archive.url, size = ?archive.size, "downloading runtime archive");
    downloader.run(vec![job], on_progress).await?;

    let kind = archive.kind;
    let (source, target) = (file.to_path_buf(), unpacked.to_path_buf());
    tokio::task::spawn_blocking(move || unpack(kind, &source, &target))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(|error| JavaError::InvalidRuntime {
            path: file.to_path_buf(),
            reason: format!("failed to extract archive: {error}"),
        })?;
    tracing::debug!(?kind, "runtime archive extracted");

    hoist(unpacked, dir).await
}

fn unpack(kind: ArchiveKind, file: &Path, into: &Path) -> io::Result<()> {
    let reader = BufReader::new(File::open(file)?);
    match kind {
        ArchiveKind::TarGz => {
            let mut archive = tar::Archive::new(GzDecoder::new(reader));
            archive.set_overwrite(true);
            archive.unpack(into)
        }
        ArchiveKind::Zip => zip::ZipArchive::new(reader)?
            .extract(into)
            .map_err(io::Error::from),
    }
}

async fn hoist(unpacked: &Path, dir: &Path) -> Result<(), JavaError> {
    let mut entries = tokio::fs::read_dir(unpacked)
        .await
        .map_err(JavaError::io(unpacked))?;
    let mut roots = Vec::new();
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(JavaError::io(unpacked))?
    {
        roots.push(entry);
    }

    let source = match roots.as_slice() {
        [root] if root.file_type().await.is_ok_and(|kind| kind.is_dir()) => root.path(),
        _ => unpacked.to_path_buf(),
    };
    tokio::fs::rename(&source, dir)
        .await
        .map_err(JavaError::io(dir))
}

fn sibling(dir: &Path, suffix: &str) -> PathBuf {
    let mut name = dir.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}
