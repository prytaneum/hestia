use chrono::{DateTime, Utc};

use crate::core::properties::Properties;

const NAMED_MODES_SINCE: &str = "2018-11-28T00:00:00Z";
const WORLD_PRESETS_SINCE: &str = "2022-03-15T00:00:00Z";
const ENABLE_STATUS_SINCE: &str = "2020-04-29T00:00:00Z";
const REQUIRE_PACK_SINCE: &str = "2020-11-04T00:00:00Z";
const SIMULATION_DISTANCE_SINCE: &str = "2021-09-23T00:00:00Z";
const HIDE_PLAYERS_SINCE: &str = "2021-11-03T00:00:00Z";
const GAME_RULES_SINCE: &str = "2025-08-20T00:00:00Z";
const WHITELISTED_SINCE: &str = "2026-06-30T00:00:00Z";

const GAMEMODE: &str = "gamemode";
const DIFFICULTY: &str = "difficulty";
const LEVEL_TYPE: &str = "level-type";
const WHITELIST: &str = "white-list";
const PRESET_NAMESPACE: &str = "minecraft:";
const GAMEMODES: [&str; 4] = ["survival", "creative", "adventure", "spectator"];
const DIFFICULTIES: [&str; 4] = ["peaceful", "easy", "normal", "hard"];
const NOW_GAME_RULES: [&str; 3] = ["pvp", "allow-nether", "spawn-monsters"];

const DEFAULTS: [(&str, &str); 18] = [
    ("max-players", "20"),
    ("online-mode", "true"),
    ("player-idle-timeout", "0"),
    (DIFFICULTY, "easy"),
    (GAMEMODE, "survival"),
    ("force-gamemode", "false"),
    ("hardcore", "false"),
    ("allow-flight", "false"),
    ("spawn-protection", "16"),
    ("level-name", "world"),
    ("level-seed", ""),
    ("generate-structures", "true"),
    ("view-distance", "10"),
    ("motd", "A Minecraft Server"),
    ("resource-pack", ""),
    ("enable-query", "false"),
    ("enable-rcon", "false"),
    ("rcon.password", ""),
];
const ADDED: [(&str, &str, &str); 5] = [
    (WHITELIST, "true", WHITELISTED_SINCE),
    ("enable-status", "true", ENABLE_STATUS_SINCE),
    ("require-resource-pack", "false", REQUIRE_PACK_SINCE),
    ("simulation-distance", "10", SIMULATION_DISTANCE_SINCE),
    ("hide-online-players", "false", HIDE_PLAYERS_SINCE),
];
const REMOVED: [(&str, &str, &str); 4] = [
    (WHITELIST, "false", WHITELISTED_SINCE),
    ("pvp", "true", GAME_RULES_SINCE),
    ("allow-nether", "true", GAME_RULES_SINCE),
    ("enable-command-block", "false", GAME_RULES_SINCE),
];

pub(super) fn defaults(released: DateTime<Utc>) -> Vec<(&'static str, &'static str)> {
    let added = ADDED
        .into_iter()
        .filter(|(.., date)| since(released, date))
        .map(|(key, value, _)| (key, value));
    let removed = REMOVED
        .into_iter()
        .filter(|(.., date)| !since(released, date))
        .map(|(key, value, _)| (key, value));
    DEFAULTS.into_iter().chain(added).chain(removed).collect()
}

pub(super) fn adapt(properties: &mut Properties, released: DateTime<Utc>) -> bool {
    let mut changed = false;
    let mut rewrite = |key: &str, translate: fn(&str, &str) -> Option<String>| {
        if let Some(value) = properties.get(key)
            && let Some(translated) = translate(key, &value)
            && translated != value
        {
            properties.set(key, &translated);
            changed = true;
        }
    };
    if !since(released, NAMED_MODES_SINCE) {
        rewrite(GAMEMODE, numbered);
        rewrite(DIFFICULTY, numbered);
    }
    if !since(released, WORLD_PRESETS_SINCE) {
        rewrite(LEVEL_TYPE, |_, value| world_type(value));
    }
    changed
}

pub(super) fn ignored(properties: &Properties, released: DateTime<Utc>) -> Vec<&'static str> {
    if !since(released, GAME_RULES_SINCE) {
        return Vec::new();
    }
    NOW_GAME_RULES
        .into_iter()
        .filter(|key| properties.get(key).as_deref() == Some("false"))
        .collect()
}

fn since(released: DateTime<Utc>, date: &str) -> bool {
    date.parse::<DateTime<Utc>>()
        .is_ok_and(|date| released >= date)
}

fn numbered(key: &str, value: &str) -> Option<String> {
    let names = match key {
        GAMEMODE => GAMEMODES,
        DIFFICULTY => DIFFICULTIES,
        _ => return None,
    };
    names
        .iter()
        .position(|name| name.eq_ignore_ascii_case(value))
        .map(|index| index.to_string())
}

fn world_type(value: &str) -> Option<String> {
    let name = value.strip_prefix(PRESET_NAMESPACE).unwrap_or(value);
    let name = match name {
        "normal" => "default",
        "large_biomes" => "largeBiomes",
        name => name,
    };
    Some(name.to_owned())
}
