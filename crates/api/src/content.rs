use common::pagination::Paginated;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{Data, Method, Route, Upload};

const DEFAULT_PROVIDER: &str = "modrinth";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    Mod,
    Plugin,
    ResourcePack,
    ShaderPack,
    DataPack,
    World,
    Modpack,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ContentSource {
    pub provider: String,
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub version: String,
    pub icon_url: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ContentFile {
    pub kind: ContentKind,
    pub folder: String,
    pub file_name: String,
    pub name: String,
    pub enabled: bool,
    pub size: u64,
    pub source: Option<ContentSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub provider: String,
    pub kind: ContentKind,
    pub id: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub author: Option<String>,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ContentUpdate {
    pub kind: ContentKind,
    pub file_name: String,
    pub provider: String,
    pub project_id: String,
    pub version_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListContent {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ContentKind>,
}

impl Route for ListContent {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/content";
    type Body = ();
    type Response = Data<Vec<ContentFile>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchContent {
    pub server: String,
    #[serde(default = "default_provider")]
    pub provider: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ContentKind>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub page: u32,
    #[serde(default)]
    pub page_size: u32,
}

impl Route for SearchContent {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/content/search";
    type Body = ();
    type Response = Paginated<Project>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListContentUpdates {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ContentKind>,
}

impl Route for ListContentUpdates {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/content/updates";
    type Body = ();
    type Response = Data<Vec<ContentUpdate>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Compatibility {
    Supported,
    Outdated { version: String },
    Unsupported,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CheckedContent {
    pub kind: ContentKind,
    pub file_name: String,
    pub name: String,
    #[serde(flatten)]
    pub compatibility: Compatibility,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CheckContent {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software: Option<String>,
    pub game_version: String,
}

impl Route for CheckContent {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/content/compatibility";
    type Body = ();
    type Response = Data<Vec<CheckedContent>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct InstallContent {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ContentRequest {
    #[serde(default = "default_provider")]
    pub provider: String,
    pub project_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ContentKind>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub missing: Vec<String>,
}

impl Route for InstallContent {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/content";
    type Body = ContentRequest;
    type Response = Data<InstallReport>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UploadContent {
    pub server: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportedContent {
    pub kind: ContentKind,
    pub name: String,
    pub source: Option<ContentSource>,
}

impl Upload for UploadContent {
    const PATH: &'static str = "/v1/servers/{server}/content/files/{name}";
    type Response = Data<ImportedContent>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ToggleContent {
    pub server: String,
    pub file: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct ContentToggle {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToggledContent {
    pub file_name: String,
}

impl Route for ToggleContent {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}/content/{file}";
    type Body = ContentToggle;
    type Response = Data<ToggledContent>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveContent {
    pub server: String,
    pub file: String,
}

impl Route for RemoveContent {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}/content/{file}";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub built_in: bool,
    pub custom: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct GetCurseForgeKey {}

impl Route for GetCurseForgeKey {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/content/curseforge-key";
    type Body = ();
    type Response = Data<KeyStatus>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct SetCurseForgeKey {}

#[derive(Serialize, Deserialize, TS)]
pub struct CurseForgeKey {
    pub key: String,
}

impl Route for SetCurseForgeKey {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/content/curseforge-key";
    type Body = CurseForgeKey;
    type Response = Data<KeyStatus>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct RemoveCurseForgeKey {}

impl Route for RemoveCurseForgeKey {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/content/curseforge-key";
    type Body = ();
    type Response = Data<KeyStatus>;
}

fn default_provider() -> String {
    DEFAULT_PROVIDER.to_owned()
}
