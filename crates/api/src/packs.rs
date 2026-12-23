use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{Data, Method, Route, Upload};
use crate::servers::Server;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Pack {
    pub name: String,
    pub version: String,
    pub link: Option<PackLink>,
    pub blocked: Vec<BlockedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PackLink {
    pub provider: String,
    pub project_id: String,
    pub version_id: String,
    pub icon_url: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct BlockedFile {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetPack {
    pub server: String,
}

impl Route for GetPack {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/pack";
    type Body = ();
    type Response = Data<Option<Pack>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct InstallPack {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PackRequest {
    pub provider: String,
    pub project_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

impl Route for InstallPack {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/pack";
    type Body = PackRequest;
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct CreateFromPack {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewPackServer {
    pub pack: PackRequest,
    pub name: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ports: BTreeMap<String, NonZeroU16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_max: Option<NonZeroU32>,
    #[serde(default)]
    pub eula: bool,
}

impl Route for CreateFromPack {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/packs/server";
    type Body = NewPackServer;
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UnlinkPack {
    pub server: String,
}

impl Route for UnlinkPack {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}/pack";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetPackUpdate {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PackUpdate {
    pub version_id: String,
    pub version: String,
}

impl Route for GetPackUpdate {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/pack/update";
    type Body = ();
    type Response = Data<Option<PackUpdate>>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadPack {
    pub server: String,
    pub name: String,
}

impl Upload for UploadPack {
    const PATH: &'static str = "/v1/servers/{server}/pack/files/{name}";
    type Response = Data<Server>;
}
