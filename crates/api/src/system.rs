use serde::{Deserialize, Serialize};

use crate::protocol::{Data, Method, Route};

pub const API_VERSION: &str = "1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub version: String,
    pub api_version: String,
    pub os: String,
    pub arch: String,
}

impl Version {
    pub fn current(version: &str) -> Self {
        Self {
            version: version.to_owned(),
            api_version: API_VERSION.to_owned(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Ping {}

impl Route for Ping {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/_ping";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct GetVersion {}

impl Route for GetVersion {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/version";
    type Body = ();
    type Response = Data<Version>;
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Shutdown {}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShutdownOptions {
    #[serde(default)]
    pub keep_servers: bool,
}

impl Route for Shutdown {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/shutdown";
    type Body = ShutdownOptions;
    type Response = ();
}
