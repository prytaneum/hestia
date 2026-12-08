use serde::{Deserialize, Serialize};

use crate::contract::{Contract, Empty};

/// A mark on one of an enabled plugin's `nav` pages.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginBadge {
    pub plugin: String,
    pub page: String,
    /// Absent is a dot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

pub struct PluginBadges;
impl Contract for PluginBadges {
    const CHANNEL: &'static str = "plugin.badges";
    type Params = Empty;
    type Result = Vec<PluginBadge>;
}
