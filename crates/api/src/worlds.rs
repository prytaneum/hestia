use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{Data, Download, Method, Route};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub name: String,
    pub active: bool,
    pub last_played: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListWorlds {
    pub server: String,
}

impl Route for ListWorlds {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/worlds";
    type Body = ();
    type Response = Data<Vec<World>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UseWorld {
    pub server: String,
    pub world: String,
}

impl Route for UseWorld {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/worlds/{world}/use";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveWorld {
    pub server: String,
    pub world: String,
}

impl Route for RemoveWorld {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}/worlds/{world}";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadWorld {
    pub server: String,
    pub world: String,
}

impl Download for DownloadWorld {
    const PATH: &'static str = "/v1/servers/{server}/worlds/{world}/content";
}
