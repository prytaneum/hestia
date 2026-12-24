use chrono::{DateTime, Utc};
use common::pagination::{Page, Paginated};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::content::{ContentKind, Project};
use crate::protocol::{Data, Method, Route};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Environment {
    Client,
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Release,
    Beta,
    Alpha,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BodyFormat {
    Markdown,
    Html,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub built_in: bool,
    pub custom: bool,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub kinds: Vec<ContentKind>,
    pub sorts: Vec<Sort>,
    pub environment: bool,
    pub key: Option<KeyStatus>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct ContentTarget {
    #[serde(default)]
    pub game_version: Option<String>,
    #[serde(default)]
    pub loaders: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub provider: String,
    pub kinds: Vec<ContentKind>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub target: ContentTarget,
    #[serde(default)]
    pub sort: Sort,
    #[serde(default)]
    pub categories: Vec<Vec<String>>,
    #[serde(default)]
    pub environment: Option<Environment>,
    #[serde(default)]
    pub page: Page,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionQuery {
    pub provider: String,
    pub project_id: String,
    pub kind: ContentKind,
    #[serde(default)]
    pub target: ContentTarget,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub name: String,
    pub group: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetails {
    pub body: String,
    pub format: BodyFormat,
    pub source_url: Option<String>,
    pub issues_url: Option<String>,
    pub wiki_url: Option<String>,
    pub discord_url: Option<String>,
    pub categories: Vec<String>,
    pub followers: Option<u64>,
    pub updated: Option<DateTime<Utc>>,
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionFile {
    pub name: String,
    pub url: Option<String>,
    pub size: u64,
    pub sha1: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectVersion {
    pub provider: String,
    pub project_id: String,
    pub id: String,
    pub number: String,
    pub channel: Channel,
    pub published: DateTime<Utc>,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub file: VersionFile,
    pub server_pack: Option<VersionFile>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct ListProviders {}

impl Route for ListProviders {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/catalog/providers";
    type Body = ();
    type Response = Data<Vec<ProviderInfo>>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct SearchCatalog {}

impl Route for SearchCatalog {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/catalog/search";
    type Body = SearchQuery;
    type Response = Paginated<Project>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct ListProjectVersions {}

impl Route for ListProjectVersions {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/catalog/versions";
    type Body = VersionQuery;
    type Response = Data<Vec<ProjectVersion>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListCategories {
    pub provider: String,
    pub kind: ContentKind,
}

impl Route for ListCategories {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/catalog/providers/{provider}/categories";
    type Body = ();
    type Response = Data<Vec<Category>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetProject {
    pub provider: String,
    pub project: String,
}

impl Route for GetProject {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/catalog/providers/{provider}/projects/{project}";
    type Body = ();
    type Response = Data<ProjectDetails>;
}

#[derive(Serialize, Deserialize, TS)]
pub struct ProviderKey {
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct SetProviderKey {
    pub provider: String,
}

impl Route for SetProviderKey {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/catalog/providers/{provider}/key";
    type Body = ProviderKey;
    type Response = Data<KeyStatus>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveProviderKey {
    pub provider: String,
}

impl Route for RemoveProviderKey {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/catalog/providers/{provider}/key";
    type Body = ();
    type Response = Data<KeyStatus>;
}
