use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use common::pagination::{Page, Paginated};
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::content::ContentKind;
use crate::protocol::{Data, Method, Route, Socket, Upload};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub ports: BTreeMap<String, u16>,
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub java: Option<u32>,
    pub restart_on_crash: bool,
    pub icon: Option<ServerIcon>,
    pub created_at: DateTime<Utc>,
    pub status: ServerStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ServerIcon {
    Generated(IconDesign),
    Image { key: Uuid },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct IconDesign {
    pub background: String,
    pub symbol: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum ServerStatus {
    Stopped,
    Resolving,
    Copying { done: u64, total: u64 },
    Java { done: u64, total: u64 },
    Downloading { done: u64, total: u64 },
    Processing,
    Starting,
    Running,
    Stopping,
    Failed { error: ErrorPayload },
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct ListServers(pub Page);

impl Route for ListServers {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers";
    type Body = ();
    type Response = Paginated<Server>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct CreateServer {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewServer {
    pub name: String,
    pub software: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software_version: Option<String>,
    pub game_version: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ports: BTreeMap<String, NonZeroU16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_max: Option<NonZeroU32>,
    #[serde(default)]
    pub jvm_args: Vec<String>,
    #[serde(default)]
    pub eula: bool,
}

impl Route for CreateServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers";
    type Body = NewServer;
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct InspectServer {}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
pub struct ServerSample {
    pub files: Vec<String>,
    pub contents: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundServer {
    pub software: Option<String>,
    pub replaces: Option<String>,
    pub software_version: Option<String>,
    pub game_version: Option<String>,
    pub port: Option<FoundPort>,
    pub worlds: Vec<String>,
    pub content: Vec<FoundContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundPort {
    pub port: u16,
    pub taken_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct FoundContent {
    pub kind: ContentKind,
    pub count: u32,
}

impl Route for InspectServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/inspect";
    type Body = ServerSample;
    type Response = Data<FoundServer>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportServer {
    pub name: String,
    pub software: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software_version: Option<String>,
    pub game_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<NonZeroU16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_max: Option<NonZeroU32>,
    #[serde(default)]
    pub eula: bool,
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub size: u64,
}

impl Upload for ImportServer {
    const PATH: &'static str = "/v1/servers/import";
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct DuplicateServer {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ServerCopy {
    pub name: String,
    #[serde(default)]
    pub tasks: bool,
}

impl Route for DuplicateServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/duplicate";
    type Body = ServerCopy;
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetServer {
    pub server: String,
}

impl Route for GetServer {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UpdateServer {
    pub server: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software_version: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ports: BTreeMap<String, NonZeroU16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_max: Option<NonZeroU32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jvm_args: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    pub java: Option<Option<NonZeroU32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart_on_crash: Option<bool>,
}

fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

impl Route for UpdateServer {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}";
    type Body = ServerUpdate;
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetServerIcon {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl Upload for SetServerIcon {
    const PATH: &'static str = "/v1/servers/{server}/icon";
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetServerIcon {
    pub server: String,
}

impl Route for GetServerIcon {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/icon";
    type Body = ();
    type Response = Data<Option<String>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveServerIcon {
    pub server: String,
}

impl Route for RemoveServerIcon {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}/icon";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListJavaVersions {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct JavaVersions {
    pub required: u32,
    pub available: Vec<u32>,
}

impl Route for ListJavaVersions {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/java";
    type Body = ();
    type Response = Data<Option<JavaVersions>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetSoftwareUpdate {
    pub server: String,
}

impl Route for GetSoftwareUpdate {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/software/update";
    type Body = ();
    type Response = Data<Option<SoftwareVersion>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveServer {
    pub server: String,
    #[serde(default)]
    pub backups: bool,
}

impl Route for RemoveServer {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/servers/{server}";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct ListSoftware {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Software {
    pub id: String,
    pub name: String,
    pub content: Vec<ContentKind>,
    pub loaders: Vec<String>,
    pub root_file: String,
    pub evidence: Vec<String>,
}

impl Route for ListSoftware {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/server-software";
    type Body = ();
    type Response = Data<Vec<Software>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListSoftwareGameVersions {
    pub software: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum GameVersionKind {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GameVersion {
    pub id: String,
    pub kind: GameVersionKind,
    pub released: DateTime<Utc>,
}

impl Route for ListSoftwareGameVersions {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/server-software/{software}/game-versions";
    type Body = ();
    type Response = Data<Vec<GameVersion>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ListSoftwareVersions {
    pub software: String,
    pub game_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct SoftwareVersion {
    pub id: String,
    pub stable: bool,
}

impl Route for ListSoftwareVersions {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/server-software/{software}/versions";
    type Body = ();
    type Response = Data<Vec<SoftwareVersion>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Property {
    pub key: String,
    pub value: String,
    pub managed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetProperties {
    pub server: String,
}

impl Route for GetProperties {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/properties";
    type Body = ();
    type Response = Data<Vec<Property>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UpdateProperties {
    pub server: String,
}

impl Route for UpdateProperties {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/servers/{server}/properties";
    type Body = BTreeMap<String, Option<String>>;
    type Response = Data<Vec<Property>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct InstallServer {
    pub server: String,
}

impl Route for InstallServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/install";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct StartServer {
    pub server: String,
}

impl Route for StartServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/start";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct StopServer {
    pub server: String,
}

impl Route for StopServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/stop";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RestartServer {
    pub server: String,
}

impl Route for RestartServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/restart";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct KillServer {
    pub server: String,
}

impl Route for KillServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/kill";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct SendCommand {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Command {
    pub command: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct CommandSent {
    pub next: u64,
}

impl Route for SendCommand {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/commands";
    type Body = Command;
    type Response = Data<CommandSent>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
pub struct GetLogs {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LogSource {
    Server,
    Command,
    Hestia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct LogMark {
    pub level: LogLevel,
    pub lead: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct LogLine {
    pub position: u64,
    pub source: LogSource,
    pub text: String,
    pub mark: Option<LogMark>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Logs {
    pub status: ServerStatus,
    pub lines: Vec<LogLine>,
    pub next: u64,
}

impl Route for GetLogs {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/logs";
    type Body = ();
    type Response = Data<Logs>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListLogFiles {
    pub server: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LogKind {
    Log,
    Crash,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct LogFile {
    pub path: String,
    pub kind: LogKind,
    pub at: DateTime<Utc>,
    pub size: u64,
    pub cause: Option<String>,
}

impl Route for ListLogFiles {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/logs/files";
    type Body = ();
    type Response = Data<Vec<LogFile>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ReadLogFile {
    pub server: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct MarkedLine {
    pub text: String,
    pub mark: Option<LogMark>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct LogText {
    pub lines: Vec<MarkedLine>,
    pub truncated: bool,
}

impl Route for ReadLogFile {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/logs/files/content";
    type Body = ();
    type Response = Data<LogText>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
pub struct OpenConsole {
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ConsoleRequest {
    Command { command: String },
    Complete { id: u64, text: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ConsoleEvent {
    Logs(Logs),
    Sent(CommandSent),
    Rejected {
        error: ErrorPayload,
    },
    Suggestions {
        id: u64,
        start: u32,
        values: Vec<String>,
    },
}

impl Socket for OpenConsole {
    const PATH: &'static str = "/v1/servers/{server}/console";
    type Request = ConsoleRequest;
    type Event = ConsoleEvent;
}
