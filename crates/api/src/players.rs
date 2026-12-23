use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::protocol::{Data, Method, Route};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Players {
    pub tracked: bool,
    pub whitelist: bool,
    pub max: u32,
    pub players: Vec<Player>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub uuid: Option<Uuid>,
    pub name: String,
    pub online_since: Option<DateTime<Utc>>,
    pub last_seen: Option<DateTime<Utc>>,
    pub operator: bool,
    pub whitelisted: bool,
    pub ban: Option<Ban>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Ban {
    pub reason: Option<String>,
    pub source: Option<String>,
    pub expires: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDetails {
    #[ts(type = "number | null")]
    pub play_seconds: Option<u64>,
    #[ts(type = "number | null")]
    pub deaths: Option<u64>,
    pub location: Option<Location>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Location {
    pub dimension: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum PlayerChange {
    Op,
    Deop,
    Allow,
    Disallow,
    Ban { reason: Option<String> },
    Pardon,
    Kick { reason: Option<String> },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct WhitelistUpdate {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListPlayers {
    pub server: String,
}

impl Route for ListPlayers {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/players";
    type Body = ();
    type Response = Data<Players>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetPlayer {
    pub server: String,
    pub player: String,
}

impl Route for GetPlayer {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/players/{player}";
    type Body = ();
    type Response = Data<PlayerDetails>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ChangePlayer {
    pub server: String,
    pub player: String,
}

impl Route for ChangePlayer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/players/{player}";
    type Body = PlayerChange;
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UpdateWhitelist {
    pub server: String,
}

impl Route for UpdateWhitelist {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}/whitelist";
    type Body = WhitelistUpdate;
    type Response = ();
}
