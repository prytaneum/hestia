use serde::{Deserialize, Serialize};

use crate::contract::Contract;
use crate::job::{Job, JobStarted};

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ArgKind {
    #[default]
    String,
    Integer,
    Boolean,
}

impl std::fmt::Display for ArgKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ArgKind::String => "string",
            ArgKind::Integer => "integer",
            ArgKind::Boolean => "boolean",
        })
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct ArgSpec {
    pub name: String,
    pub kind: ArgKind,
    pub required: bool,
    pub summary: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct CommandSpec {
    pub name: String,
    pub summary: String,
    pub args: Vec<ArgSpec>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRunParams {
    /// Empty generates one.
    pub id: String,
    pub plugin: String,
    pub command: String,
    /// A JSON object.
    pub args: String,
    /// The front-end's BCP 47 locale, which the plugin's `messages.text` reads first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRunProgress {
    pub current: u64,
    pub total: u64,
    pub message: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRunDone {}

/// A cancel is raised for the plugin to see between steps, and a plugin still
/// running 5 s later is dropped. The job is `cancelled` either way: what the
/// plugin already wrote to its own files stays, and its named locks are released.
pub struct PluginRun;
impl Contract for PluginRun {
    const CHANNEL: &'static str = "plugin.run";
    type Params = PluginRunParams;
    type Result = JobStarted;
}

impl Job for PluginRun {
    type Progress = PluginRunProgress;
    type Done = PluginRunDone;
}
