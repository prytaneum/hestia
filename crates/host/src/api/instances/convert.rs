//! What a plugin reads goes out as the WIT records; secrets and paths never do.

use proto::instance::{InstanceDetails, InstanceInfo, ServerEntry, WorldInfo};
use proto::screenshot::Screenshot;

use super::bindings::hestia::instances::types as wit;

impl From<InstanceInfo> for wit::Instance {
    fn from(info: InstanceInfo) -> Self {
        wit::Instance {
            id: info.id,
            name: info.name,
            flavor: info.flavor,
            game_version: info.game_version,
            loader_version: info.loader_version,
            java_major: info.java_major,
            last_played_unix: info.last_played_unix,
            playtime_seconds: info.playtime_seconds,
        }
    }
}

impl From<InstanceDetails> for wit::Instance {
    fn from(details: InstanceDetails) -> Self {
        wit::Instance {
            id: details.id,
            name: details.name,
            flavor: details.flavor,
            game_version: details.game_version,
            loader_version: details.loader_version,
            java_major: details.java_major,
            last_played_unix: details.last_played_unix,
            playtime_seconds: details.playtime_seconds,
        }
    }
}

impl From<WorldInfo> for wit::WorldInfo {
    fn from(world: WorldInfo) -> Self {
        wit::WorldInfo {
            folder: world.folder,
            name: world.name,
            version: world.version,
            last_played_unix: world.last_played_unix,
            size_bytes: world.size_bytes,
        }
    }
}

impl From<ServerEntry> for wit::ServerEntry {
    fn from(entry: ServerEntry) -> Self {
        wit::ServerEntry {
            name: entry.name,
            address: entry.address,
            accept_textures: entry.accept_textures,
        }
    }
}

impl From<Screenshot> for wit::Screenshot {
    fn from(shot: Screenshot) -> Self {
        wit::Screenshot {
            file: shot.file,
            taken_unix: shot.taken_unix,
            bytes: shot.bytes,
        }
    }
}
