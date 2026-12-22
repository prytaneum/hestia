use common::pagination::Paginated;
use serde::{Deserialize, Serialize};

use crate::protocol::{Data, Method, Route, Upload, segment, with_query};

const DEFAULT_PROVIDER: &str = "modrinth";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentFile {
    pub kind: ContentKind,
    pub file_name: String,
    pub name: String,
    pub enabled: bool,
    pub size: u64,
    pub source: Option<ContentSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentUpdate {
    pub kind: ContentKind,
    pub file_name: String,
    pub provider: String,
    pub project_id: String,
    pub version_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListContent {
    #[serde(skip_serializing)]
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ContentKind>,
}

impl Route for ListContent {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/content";
    type Body = ();
    type Response = Data<Vec<ContentFile>>;

    fn path(&self) -> String {
        with_query(
            &format!("/v1/servers/{}/content", segment(&self.server)),
            self,
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchContent {
    #[serde(skip_serializing)]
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

    fn path(&self) -> String {
        with_query(
            &format!("/v1/servers/{}/content/search", segment(&self.server)),
            self,
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListContentUpdates {
    #[serde(skip_serializing)]
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ContentKind>,
}

impl Route for ListContentUpdates {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/content/updates";
    type Body = ();
    type Response = Data<Vec<ContentUpdate>>;

    fn path(&self) -> String {
        with_query(
            &format!("/v1/servers/{}/content/updates", segment(&self.server)),
            self,
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct InstallContent {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub missing: Vec<String>,
}

impl Route for InstallContent {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/content";
    type Body = ContentRequest;
    type Response = Data<InstallReport>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/content", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct UploadContent {
    pub server: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedContent {
    pub kind: ContentKind,
    pub name: String,
    pub source: Option<ContentSource>,
}

impl Upload for UploadContent {
    const PATH: &'static str = "/v1/servers/{server}/content/files/{name}";
    type Response = Data<ImportedContent>;

    fn path(&self) -> String {
        format!(
            "/v1/servers/{}/content/files/{}",
            segment(&self.server),
            segment(&self.name)
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ToggleContent {
    pub server: String,
    pub file: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ContentToggle {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToggledContent {
    pub file_name: String,
}

impl Route for ToggleContent {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}/content/{file}";
    type Body = ContentToggle;
    type Response = Data<ToggledContent>;

    fn path(&self) -> String {
        format!(
            "/v1/servers/{}/content/{}",
            segment(&self.server),
            segment(&self.file)
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveContent {
    pub server: String,
    pub file: String,
}

impl Route for RemoveContent {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}/content/{file}";
    type Body = ();
    type Response = ();

    fn path(&self) -> String {
        format!(
            "/v1/servers/{}/content/{}",
            segment(&self.server),
            segment(&self.file)
        )
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub built_in: bool,
    pub custom: bool,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct GetCurseForgeKey {}

impl Route for GetCurseForgeKey {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/content/curseforge-key";
    type Body = ();
    type Response = Data<KeyStatus>;
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SetCurseForgeKey {}

#[derive(Serialize, Deserialize)]
pub struct CurseForgeKey {
    pub key: String,
}

impl Route for SetCurseForgeKey {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/content/curseforge-key";
    type Body = CurseForgeKey;
    type Response = Data<KeyStatus>;
}

#[derive(Debug, Clone, Copy, Deserialize)]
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
