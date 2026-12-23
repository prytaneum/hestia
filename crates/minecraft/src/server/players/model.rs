use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Players {
    pub tracked: bool,
    pub whitelist: bool,
    pub max: u32,
    pub players: Vec<Player>,
}

#[derive(Debug, Clone, Default)]
pub struct Player {
    pub uuid: Option<Uuid>,
    pub name: String,
    pub online_since: Option<DateTime<Utc>>,
    pub last_seen: Option<DateTime<Utc>>,
    pub operator: bool,
    pub whitelisted: bool,
    pub ban: Option<Ban>,
}

#[derive(Debug, Clone)]
pub struct Ban {
    pub reason: Option<String>,
    pub source: Option<String>,
    pub expires: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerDetails {
    pub play_seconds: Option<u64>,
    pub deaths: Option<u64>,
    pub location: Option<Location>,
}

#[derive(Debug, Clone)]
pub struct Location {
    pub dimension: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerChange {
    Op,
    Deop,
    Allow,
    Disallow,
    Ban { reason: Option<String> },
    Pardon,
    Kick { reason: Option<String> },
}
