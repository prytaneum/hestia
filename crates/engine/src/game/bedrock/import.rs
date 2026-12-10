//! Bringing a `.mcworld` archive into a Bedrock server's `data/worlds/`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use minecraft::data::world::bedrock::{describe, LEVEL_DAT};
use proto::error::{ArchiveFault, ArchiveFormat, ErrorInfo};
use proto::instance::WorldInfo;
use proto::minecraft::{ProvisionPhase, ProvisionProgress};

use crate::cancel::Job;

const STAGING: &str = ".import.part";
const MAX_SLUG_CHARS: usize = 64;

/// Unpack a `.mcworld` into `data/worlds/<slug>` and describe it. The slug comes
/// from the world's own name and never collides with an existing folder. The
/// world is extracted beside its destination and renamed into place, so a
/// failure or a cancel leaves no partial folder.
pub fn import(data_dir: &Path, archive: &Path, job: &Job<'_>) -> Result<WorldInfo> {
    let not_a_world = |reason| ErrorInfo::ArchiveInvalid {
        format: ArchiveFormat::Zip,
        reason,
    };
    let is_mcworld = archive
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mcworld"));
    if !is_mcworld || !archive.is_file() {
        return Err(not_a_world(ArchiveFault::NotAnArchive).into());
    }
    let root = world_root(archive)?;

    let worlds = data_dir.join("worlds");
    let staging = worlds.join(STAGING);
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&worlds)
        .with_context(|| format!("cannot create {}", worlds.display()))?;

    let placed = unpack(archive, &root, &worlds, &staging, job);
    if placed.is_err() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    let folder = placed?;
    tracing::info!(folder, "imported a bedrock world");
    Ok(describe(&worlds, &folder))
}

fn unpack(
    archive: &Path,
    root: &Path,
    worlds: &Path,
    staging: &Path,
    job: &Job<'_>,
) -> Result<String> {
    crate::archive::extract_zip_under(archive, root, staging, |done, total| {
        job.check()?;
        job.report(&ProvisionProgress {
            phase: ProvisionPhase::Extract,
            current: done,
            total,
            ..ProvisionProgress::default()
        });
        Ok(())
    })?;
    job.check()?;

    let described = describe(worlds, STAGING);
    let name = match described.name.as_str() {
        STAGING => archive
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
        name => name.to_string(),
    };
    let folder = free_folder(worlds, &slug(&name));
    std::fs::rename(staging, worlds.join(&folder))
        .with_context(|| format!("cannot move the world into {folder}"))?;
    Ok(folder)
}

/// Where `level.dat` sits in the archive: its root, or its one top folder.
/// A member path that would escape the destination refuses the whole archive.
fn world_root(archive: &Path) -> Result<PathBuf> {
    let invalid = |reason| ErrorInfo::ArchiveInvalid {
        format: ArchiveFormat::Zip,
        reason,
    };
    let file = std::fs::File::open(archive)
        .with_context(|| format!("cannot open {}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| invalid(ArchiveFault::NotAnArchive))?;

    let mut nested = Vec::new();
    let mut at_root = false;
    for i in 0..zip.len() {
        let entry = zip
            .by_index(i)
            .map_err(|_| invalid(ArchiveFault::NotAnArchive))?;
        let path = entry
            .enclosed_name()
            .ok_or_else(|| invalid(ArchiveFault::UnsafePath))?;
        if entry.is_dir() || path.file_name().is_none_or(|name| name != LEVEL_DAT) {
            continue;
        }
        match path.components().count() {
            1 => at_root = true,
            2 => nested.push(path.parent().unwrap_or(Path::new("")).to_path_buf()),
            _ => {}
        }
    }
    match (at_root, nested.as_slice()) {
        (true, _) => Ok(PathBuf::new()),
        (false, [only]) => Ok(only.clone()),
        _ => Err(invalid(ArchiveFault::WorldMissing).into()),
    }
}

/// A folder name safe to hand to the server as `level-name`.
fn slug(name: &str) -> String {
    let mapped: String = name
        .chars()
        .map(
            |c| match c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                true => c,
                false => '-',
            },
        )
        .take(MAX_SLUG_CHARS)
        .collect();
    match mapped.trim_matches(|c| c == '-' || c == ' ') {
        "" => "world".to_string(),
        trimmed => trimmed.to_string(),
    }
}

fn free_folder(worlds: &Path, wanted: &str) -> String {
    let mut candidate = wanted.to_string();
    let mut n = 2;
    while worlds.join(&candidate).exists() {
        candidate = format!("{wanted}-{n}");
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::write::SimpleFileOptions;

    use super::*;
    use crate::cancel::Cancel;

    /// A `level.dat` naming its world: the storage header, then a little-endian
    /// root compound holding only `LevelName`.
    fn level_dat(world: &str) -> Vec<u8> {
        let mut payload = vec![10, 0, 0, 8, 9, 0];
        payload.extend_from_slice(b"LevelName");
        payload.extend_from_slice(&(world.len() as u16).to_le_bytes());
        payload.extend_from_slice(world.as_bytes());
        payload.push(0);
        let mut bytes = 10u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&payload);
        bytes
    }

    fn mcworld(dir: &Path, name: &str, members: &[(&str, Vec<u8>)]) -> PathBuf {
        let path = dir.join(name);
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        for (member, bytes) in members {
            zip.start_file(*member, SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    fn run_import(data: &Path, archive: &Path) -> Result<WorldInfo> {
        import(data, archive, &Job::new(&|_| {}, &Cancel::new()))
    }

    #[test]
    fn a_world_at_the_archive_root_or_in_one_folder_imports() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let level = level_dat("Root World");
        let rooted = mcworld(
            dir.path(),
            "r.mcworld",
            &[("level.dat", level.clone()), ("db/x", vec![1])],
        );
        let folded = mcworld(
            dir.path(),
            "f.mcworld",
            &[("Top/level.dat", level), ("Top/db/x", vec![1])],
        );

        let first = run_import(&data, &rooted).unwrap();
        assert_eq!(first.folder, "Root World");
        assert!(first.read);
        assert!(data.join("worlds/Root World/db/x").is_file());

        let second = run_import(&data, &folded).unwrap();
        assert_eq!(
            second.folder, "Root World-2",
            "a collision gets its own folder"
        );
        assert!(data.join("worlds/Root World-2/db/x").is_file());
        assert!(!data.join("worlds").join(STAGING).exists());
    }

    #[test]
    fn an_unsafe_or_worldless_archive_is_refused_and_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let escape = mcworld(dir.path(), "e.mcworld", &[("../level.dat", level_dat("E"))]);
        let empty = mcworld(dir.path(), "n.mcworld", &[("db/x", vec![1])]);
        let two = mcworld(
            dir.path(),
            "t.mcworld",
            &[
                ("A/level.dat", level_dat("A")),
                ("B/level.dat", level_dat("B")),
            ],
        );
        let wrong_ext = mcworld(dir.path(), "w.zip", &[("level.dat", level_dat("W"))]);

        for (archive, fault) in [
            (escape, ArchiveFault::UnsafePath),
            (empty, ArchiveFault::WorldMissing),
            (two, ArchiveFault::WorldMissing),
            (wrong_ext, ArchiveFault::NotAnArchive),
        ] {
            let error = run_import(&data, &archive).unwrap_err();
            match error.downcast_ref::<ErrorInfo>() {
                Some(ErrorInfo::ArchiveInvalid { reason, .. }) => assert_eq!(*reason, fault),
                other => panic!("unexpected {other:?}"),
            }
        }
        assert!(!data.join("worlds").exists());
    }

    #[test]
    fn a_cancelled_import_leaves_no_folder() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let archive = mcworld(dir.path(), "c.mcworld", &[("level.dat", level_dat("C"))]);
        let cancel = Cancel::new();
        cancel.cancel();

        assert!(import(&data, &archive, &Job::new(&|_| {}, &cancel)).is_err());
        assert_eq!(std::fs::read_dir(data.join("worlds")).unwrap().count(), 0);
    }
}
