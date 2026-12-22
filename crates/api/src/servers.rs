use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::{Data, Method, Route};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub game_version: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct CreateServer {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewServer {
    pub name: String,
    pub software: String,
    pub game_version: String,
}

impl Route for CreateServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers";
    type Body = NewServer;
    type Response = Data<Server>;
}
