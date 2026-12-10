//! In-process archive extraction — the `tar` + `flate2` and `zip` crates replace
//! shelling out to the system `tar`/`bsdtar`, so it behaves the same on every
//! platform.

use std::fs::File;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

/// Extract `archive` into `dest`.
pub fn extract_archive(archive: &Path, dest: &Path) -> Result<()> {
    unpack(archive, dest, true)
}

/// [`extract_archive`] for an archive nobody vouched for: a tar's symbolic and hard links are
/// skipped, as one could point a later write anywhere under `dest`.
pub fn extract_archive_unlinked(archive: &Path, dest: &Path) -> Result<()> {
    unpack(archive, dest, false)
}

pub fn member_paths(archive: &Path) -> Result<Vec<PathBuf>> {
    let name = archive
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let file = File::open(archive).with_context(|| format!("cannot open {}", archive.display()))?;
    if name.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(file).context("opening zip archive")?;
        (0..zip.len())
            .map(|i| {
                zip.by_index_raw(i)?
                    .enclosed_name()
                    .context("zip archive contains an unsafe path")
            })
            .collect()
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        tar.entries()
            .context("reading tar entries")?
            .map(|entry| Ok(entry?.path()?.into_owned()))
            .collect()
    } else {
        bail!("unsupported archive format: {name}");
    }
}

fn unpack(archive: &Path, dest: &Path, links: bool) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    let name = archive
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();

    if name.ends_with(".zip") {
        extract_zip_under(archive, Path::new(""), dest, |_, _| Ok(()))
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        extract_tar_gz(archive, dest, links)
    } else {
        bail!("unsupported archive format: {name}");
    }
}

fn extract_tar_gz(archive: &Path, dest: &Path, links: bool) -> Result<()> {
    let file = File::open(archive).with_context(|| format!("cannot open {}", archive.display()))?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut tar = tar::Archive::new(decoder);
    tar.set_preserve_permissions(true);
    tar.set_overwrite(true);

    for entry in tar.entries().context("reading tar entries")? {
        let mut entry = entry?;
        let kind = entry.header().entry_type();
        if !links && (kind.is_symlink() || kind.is_hard_link()) {
            tracing::warn!(entry = %entry.path()?.display(), "skipped a link in an archive");
            continue;
        }
        entry.unpack_in(dest).context("extracting tar entry")?;
    }
    Ok(())
}

/// Extract the zip members under `root` into `dest` with `root` stripped
/// (an empty `root` takes everything). `after_file(done, total)` runs after
/// each file with uncompressed byte counts and may abort the extraction.
pub fn extract_zip_under(
    archive: &Path,
    root: &Path,
    dest: &Path,
    mut after_file: impl FnMut(u64, u64) -> Result<()>,
) -> Result<()> {
    let file = File::open(archive).with_context(|| format!("cannot open {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("opening zip archive")?;
    std::fs::create_dir_all(dest)?;

    let mut members = Vec::new();
    let mut total = 0;
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let Some(path) = entry.enclosed_name() else {
            bail!("zip archive contains an unsafe path");
        };
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        if relative.as_os_str().is_empty() {
            continue;
        }
        total += entry.size();
        members.push((i, relative.to_path_buf()));
    }

    let mut done = 0;
    for (i, relative) in members {
        let mut entry = zip.by_index(i)?;
        let out = dest.join(relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&out)?;
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut writer = File::create(&out)?;
            std::io::copy(&mut entry, &mut writer)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = entry.unix_mode() {
                    let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode));
                }
            }
        }
        done += entry.size();
        after_file(done, total)?;
    }
    Ok(())
}
