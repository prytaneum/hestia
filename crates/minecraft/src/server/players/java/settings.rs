use std::str::FromStr;

use uuid::Uuid;

use crate::core::properties::Properties;

pub(super) const WHITELIST: &str = "white-list";
const MAX_PLAYERS: &str = "max-players";
const ONLINE_MODE: &str = "online-mode";
const OPERATOR_LEVEL: &str = "op-permission-level";
const DEFAULT_MAX_PLAYERS: u32 = 20;
const DEFAULT_OPERATOR_LEVEL: u8 = 4;
const OFFLINE_UUID_VERSION: usize = 3;

pub(super) struct Settings {
    pub whitelist: bool,
    pub max_players: u32,
    pub online_mode: bool,
    pub operator_level: u8,
}

impl Settings {
    pub(super) fn of(properties: &Properties) -> Self {
        Self {
            whitelist: value(properties, WHITELIST).unwrap_or(false),
            max_players: value(properties, MAX_PLAYERS).unwrap_or(DEFAULT_MAX_PLAYERS),
            online_mode: value(properties, ONLINE_MODE).unwrap_or(true),
            operator_level: value(properties, OPERATOR_LEVEL).unwrap_or(DEFAULT_OPERATOR_LEVEL),
        }
    }

    pub(super) fn accepts(&self, uuid: Option<Uuid>) -> bool {
        !self.online_mode || uuid.is_none_or(|uuid| uuid.get_version_num() != OFFLINE_UUID_VERSION)
    }
}

fn value<T: FromStr>(properties: &Properties, key: &str) -> Option<T> {
    properties.get(key)?.trim().parse().ok()
}
