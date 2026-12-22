use std::collections::BTreeMap;
use std::num::{NonZeroU16, NonZeroU32};

use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use common::pagination::{Page, Paginated};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::content::ContentKind;
use crate::protocol::{Data, Method, Route, Socket, paged, segment, with_query};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub created_at: DateTime<Utc>,
    pub status: ServerStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum ServerStatus {
    Stopped,
    Resolving,
    Java { done: u64, total: u64 },
    Downloading { done: u64, total: u64 },
    Processing,
    Starting,
    Running,
    Stopping,
    Failed { error: ErrorPayload },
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software_version: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ports: BTreeMap<String, NonZeroU16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_max: Option<NonZeroU32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jvm_args: Option<Vec<String>>,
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

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ListSoftware {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Software {
    pub id: String,
    pub name: String,
    pub content: Vec<ContentKind>,
    pub loaders: Vec<String>,
}

impl Route for ListSoftware {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/server-software";
    type Body = ();
    type Response = Data<Vec<Software>>;
}

#[derive(Debug, Clone, Deserialize)]
pub struct ListSoftwareGameVersions {
    pub software: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameVersionKind {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

    fn path(&self) -> String {
        format!(
            "/v1/server-software/{}/game-versions",
            segment(&self.software)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSoftwareVersions {
    #[serde(skip_serializing)]
    pub software: String,
    pub game_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoftwareVersion {
    pub id: String,
    pub stable: bool,
}

impl Route for ListSoftwareVersions {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/server-software/{software}/versions";
    type Body = ();
    type Response = Data<Vec<SoftwareVersion>>;

    fn path(&self) -> String {
        with_query(
            &format!("/v1/server-software/{}/versions", segment(&self.software)),
            self,
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Property {
    pub key: String,
    pub value: String,
    pub managed: bool,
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

#[derive(Debug, Clone, Deserialize)]
pub struct InstallServer {
    pub server: String,
}

impl Route for InstallServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/install";
    type Body = ();
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/install", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct StartServer {
    pub server: String,
}

impl Route for StartServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/start";
    type Body = ();
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/start", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct StopServer {
    pub server: String,
}

impl Route for StopServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/stop";
    type Body = ();
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/stop", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RestartServer {
    pub server: String,
}

impl Route for RestartServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/restart";
    type Body = ();
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/restart", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct KillServer {
    pub server: String,
}

impl Route for KillServer {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/kill";
    type Body = ();
    type Response = Data<Server>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/kill", segment(&self.server))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SendCommand {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Command {
    pub command: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CommandSent {
    pub next: u64,
}

impl Route for SendCommand {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/commands";
    type Body = Command;
    type Response = Data<CommandSent>;

    fn path(&self) -> String {
        format!("/v1/servers/{}/commands", segment(&self.server))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetLogs {
    #[serde(skip_serializing)]
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LogSource {
    Server,
    Command,
    Hestia,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogLine {
    pub position: u64,
    pub source: LogSource,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

    fn path(&self) -> String {
        with_query(&format!("/v1/servers/{}/logs", segment(&self.server)), self)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenConsole {
    #[serde(skip_serializing)]
    pub server: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ConsoleRequest {
    Command { command: String },
    Complete { id: u64, text: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

    fn path(&self) -> String {
        with_query(
            &format!("/v1/servers/{}/console", segment(&self.server)),
            self,
        )
    }
}
