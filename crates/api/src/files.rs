use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::protocol::{Data, Download, Method, Route, Upload};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct FileEntry {
    pub name: String,
    pub directory: bool,
    pub size: u64,
    pub modified: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListFiles {
    pub server: String,
    #[serde(default)]
    pub path: String,
}

impl Route for ListFiles {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/files";
    type Body = ();
    type Response = Data<Vec<FileEntry>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CreateFolder {
    pub server: String,
    pub path: String,
}

impl Route for CreateFolder {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/files";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct MoveFile {
    pub server: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct FileTarget {
    pub to: String,
}

impl Route for MoveFile {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}/files";
    type Body = FileTarget;
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveFile {
    pub server: String,
    pub path: String,
}

impl Route for RemoveFile {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}/files";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadFile {
    pub server: String,
    #[serde(default)]
    pub path: String,
}

impl Download for ReadFile {
    const PATH: &'static str = "/v1/servers/{server}/files/content";
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteFile {
    pub server: String,
    pub path: String,
}

impl Upload for WriteFile {
    const PATH: &'static str = "/v1/servers/{server}/files/content";
    type Response = ();
}
