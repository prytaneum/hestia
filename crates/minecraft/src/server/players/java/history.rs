use std::io::{self, Read};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use flate2::read::GzDecoder;
use serde_json::Value;
use uuid::Uuid;

use crate::core::fs;
use crate::core::nbt::{self, Field};
use crate::server::players::{Location, Player, PlayerDetails};

const SAVES: [&str; 2] = ["playerdata", "players/data"];
const STATS: [&str; 2] = ["stats", "players/stats"];
const SAVE_EXTENSION: &str = "dat";
const STATS_EXTENSION: &str = "json";
pub(super) const MAX_FILE: u64 = 32 * 1024 * 1024;
const TICKS_PER_SECOND: u64 = 20;
const PLAY_TIME: [&str; 3] = [
    "/stats/minecraft:custom/minecraft:play_time",
    "/stats/minecraft:custom/minecraft:play_one_minute",
    "/stat.playOneMinute",
];
const DEATHS: [&str; 2] = ["/stats/minecraft:custom/minecraft:deaths", "/stat.deaths"];
const NUMBERED_DIMENSIONS: [(i32, &str); 3] = [
    (-1, "minecraft:the_nether"),
    (0, "minecraft:overworld"),
    (1, "minecraft:the_end"),
];

pub(super) async fn with_last_seen(world: &Path, mut players: Vec<Player>) -> Vec<Player> {
    let world = world.to_path_buf();
    fs::blocking(move || {
        for player in &mut players {
            player.last_seen = player.uuid.and_then(|uuid| last_seen(&world, uuid));
        }
        players
    })
    .await
}

fn last_seen(world: &Path, uuid: Uuid) -> Option<DateTime<Utc>> {
    let save = find(world, SAVES, uuid, SAVE_EXTENSION)?;
    Some(save.metadata().ok()?.modified().ok()?.into())
}

pub(super) async fn details(world: &Path, uuid: Uuid) -> PlayerDetails {
    let save = find(world, SAVES, uuid, SAVE_EXTENSION);
    let stats = find(world, STATS, uuid, STATS_EXTENSION);
    fs::blocking(move || {
        let stats = stats
            .and_then(|path| read(&path, |file| file).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let count = |places: &[&str]| {
            let stats = stats.as_ref()?;
            let count = places
                .iter()
                .find_map(|place| stats.pointer(place)?.as_u64());
            Some(count.unwrap_or_default())
        };
        PlayerDetails {
            play_seconds: count(&PLAY_TIME).map(|ticks| ticks / TICKS_PER_SECOND),
            deaths: count(&DEATHS),
            location: save.and_then(|path| location(&read(&path, GzDecoder::new).ok()?)),
        }
    })
    .await
}

fn find(world: &Path, folders: [&str; 2], uuid: Uuid, extension: &str) -> Option<PathBuf> {
    folders
        .into_iter()
        .map(|folder| world.join(folder).join(format!("{uuid}.{extension}")))
        .find(|path| path.is_file())
}

fn read<R: Read>(path: &Path, decode: impl FnOnce(std::fs::File) -> R) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    decode(std::fs::File::open(path)?)
        .take(MAX_FILE)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn location(save: &[u8]) -> Option<Location> {
    let fields = nbt::root(save).ok()?;
    let field = |name: &str| fields.iter().find(|field| field.name == name.as_bytes());
    let position = field("Pos").filter(|field| field.tag == nbt::LIST)?;
    let position: Vec<f64> = nbt::list(position.payload)
        .ok()?
        .into_iter()
        .filter_map(|number| Some(f64::from_be_bytes(number.try_into().ok()?)))
        .collect();
    let &[x, y, z] = position.as_slice() else {
        return None;
    };
    Some(Location {
        dimension: dimension(field("Dimension")?)?,
        x,
        y,
        z,
    })
}

fn dimension(field: &Field<'_>) -> Option<String> {
    field.text().or_else(|| {
        let number = field.int()?;
        NUMBERED_DIMENSIONS
            .iter()
            .find(|(known, _)| *known == number)
            .map(|(_, name)| (*name).to_owned())
    })
}
