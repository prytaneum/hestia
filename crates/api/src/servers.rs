use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use common::pagination::{Page, Paginated};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::{Data, Method, Route, paged, segment};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub game_version: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(transparent)]
pub struct ListServers(pub Page);

impl Route for ListServers {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers";
    type Body = ();
    type Response = Paginated<Server>;

    fn path(&self) -> String {
        paged(Self::PATH, self.0)
    }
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

#[derive(Debug, Clone, Deserialize)]
pub struct GetServer {
    pub server: String,
}

impl Route for GetServer {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}";
    type Body = ();
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateServer {
    pub server: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_version: Option<String>,
}

impl Route for UpdateServer {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}";
    type Body = ServerUpdate;
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveServer {
    pub server: String,
}

impl Route for RemoveServer {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}";
    type Body = ();
    type Response = ();

    fn path(&self) -> String {
        format!("/v1/servers/{}", segment(&self.server))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GetProperties {
    pub server: String,
}

impl Route for GetProperties {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/properties";
    type Body = ();
    type Response = Data<Vec<Property>>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/properties", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateProperties {
    pub server: String,
}

impl Route for UpdateProperties {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}/properties";
    type Body = BTreeMap<String, Option<String>>;
    type Response = Data<Vec<Property>>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/properties", segment(&self.server))
    }
}
