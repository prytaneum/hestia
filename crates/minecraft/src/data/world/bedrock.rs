//! Bedrock worlds: a folder under `data/worlds/` holding `level.dat`,
//! `levelname.txt` and `world_icon.jpeg`, described the way
//! [`java`](super::java) describes a Java save — every field best-effort, so a
//! damaged world still lists as its folder (0022).

use std::path::Path;

use proto::instance::{Difficulty, GameMode, WorldInfo};

use super::read_icon;
use crate::data::nbt::{self, Level};

pub const LEVEL_DAT: &str = "level.dat";
const LEVEL_NAME_TXT: &str = "levelname.txt";
const ICON: &str = "world_icon.jpeg";

/// The size of the `level.dat` header: a storage version and the payload length.
const HEADER_LEN: usize = 8;

pub fn describe(worlds_dir: &Path, folder: &str) -> WorldInfo {
    let dir = worlds_dir.join(folder);
    let mut world = WorldInfo {
        folder: folder.to_string(),
        name: folder.to_string(),
        size_bytes: common::fsys::dir_size(&dir),
        icon: read_icon(&dir.join(ICON)),
        ..WorldInfo::default()
    };
    if let Some(name) = std::fs::read_to_string(dir.join(LEVEL_NAME_TXT))
        .ok()
        .and_then(|text| text.lines().next().map(|line| line.trim().to_string()))
        .filter(|name| !name.is_empty())
    {
        world.name = name;
    }

    let Some(level) = read_level(&dir.join(LEVEL_DAT)) else {
        return world;
    };
    world.read = true;
    if let Some(name) = level.name.filter(|name| !name.trim().is_empty()) {
        world.name = name;
    }
    world.game_mode = game_mode(level.game_type.unwrap_or_default());
    world.difficulty = difficulty(level.difficulty.unwrap_or_default());
    // Bedrock stores LastPlayed in seconds, unlike Java's milliseconds.
    world.last_played_unix = level.last_played.filter(|seconds| *seconds > 0);
    world.version = level
        .last_opened_with
        .map(|parts| {
            let parts: Vec<String> = parts.iter().take(3).map(i32::to_string).collect();
            parts.join(".")
        })
        .unwrap_or_default();
    world
}

/// Every world folder, the active one first and then the most recently played.
pub fn list(worlds_dir: &Path, active: &str) -> Vec<WorldInfo> {
    let mut worlds: Vec<WorldInfo> = std::fs::read_dir(worlds_dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|folder| !folder.starts_with('.'))
        .map(|folder| describe(worlds_dir, &folder))
        .collect();
    worlds.sort_by(|a, b| {
        (a.folder != active)
            .cmp(&(b.folder != active))
            .then(b.last_played_unix.cmp(&a.last_played_unix))
            .then(a.folder.cmp(&b.folder))
    });
    worlds
}

fn read_level(path: &Path) -> Option<Level> {
    let bytes = std::fs::read(path).ok()?;
    let payload = payload(&bytes)?;
    nbt::read_level(payload)
        .map_err(|error| tracing::debug!(path = %path.display(), %error, "cannot read level.dat"))
        .ok()
}

fn payload(bytes: &[u8]) -> Option<&[u8]> {
    let length = u32::from_le_bytes(bytes.get(4..HEADER_LEN)?.try_into().ok()?);
    bytes.get(HEADER_LEN..HEADER_LEN.checked_add(usize::try_from(length).ok()?)?)
}

fn game_mode(value: i32) -> GameMode {
    match value {
        1 => GameMode::Creative,
        2 => GameMode::Adventure,
        3 | 6 => GameMode::Spectator,
        _ => GameMode::Survival,
    }
}

fn difficulty(value: i32) -> Difficulty {
    match value {
        0 => Difficulty::Peaceful,
        1 => Difficulty::Easy,
        3 => Difficulty::Hard,
        _ => Difficulty::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::nbt::tests::level_payload;

    fn level_dat(world: &str) -> Vec<u8> {
        let payload = level_payload(world);
        let mut bytes = 10u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&payload);
        bytes
    }

    #[test]
    fn a_world_is_described_from_its_level_dat() {
        let dir = tempfile::tempdir().unwrap();
        let world = dir.path().join("Bedrock level");
        std::fs::create_dir_all(&world).unwrap();
        std::fs::write(world.join(LEVEL_DAT), level_dat("My Realm")).unwrap();
        std::fs::write(world.join(ICON), b"jpeg").unwrap();

        let info = describe(dir.path(), "Bedrock level");
        assert!(info.read);
        assert_eq!(info.folder, "Bedrock level");
        assert_eq!(info.name, "My Realm");
        assert_eq!(info.version, "1.21.44");
        assert_eq!(info.game_mode, GameMode::Creative);
        assert_eq!(info.difficulty, Difficulty::Hard);
        assert_eq!(info.last_played_unix, Some(1_751_000_000));
        assert!(!info.icon.is_empty());
    }

    #[test]
    fn a_corrupt_world_lists_as_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        for (folder, bytes) in [("corrupt", Some(&b"garbage"[..])), ("bare", None)] {
            let world = dir.path().join(folder);
            std::fs::create_dir_all(&world).unwrap();
            if let Some(bytes) = bytes {
                std::fs::write(world.join(LEVEL_DAT), bytes).unwrap();
            }
            let info = describe(dir.path(), folder);
            assert!(!info.read);
            assert_eq!(info.name, folder);
        }
    }

    #[test]
    fn the_active_world_lists_first_then_newest() {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["a", "b", "active"] {
            std::fs::create_dir_all(dir.path().join(folder)).unwrap();
        }
        std::fs::create_dir_all(dir.path().join(".import.part")).unwrap();
        std::fs::write(dir.path().join("b").join(LEVEL_DAT), level_dat("B")).unwrap();

        let folders: Vec<String> = list(dir.path(), "active")
            .into_iter()
            .map(|w| w.folder)
            .collect();
        assert_eq!(folders, ["active", "b", "a"]);
    }
}
