use serde::{Deserialize, Serialize};

use super::registry::PluginTarget;
use crate::change::Scope;
use crate::contract::Contract;

/// What the user chose about a plugin's UI. The daemon keeps it, so every desktop agrees.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiState {
    /// Set after repeated watchdog kills; no worker runs until it is cleared.
    pub paused: bool,
    /// Widget ids that start with the app.
    pub keep_live: Vec<String>,
}

/// A built-in answers the default and refuses a write: it draws no module.
pub struct PluginUiStateRead;
impl Contract for PluginUiStateRead {
    const CHANNEL: &'static str = "plugin.ui.state";
    type Params = PluginTarget;
    type Result = PluginUiState;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiStateParams {
    pub id: String,
    /// Absent keeps what is stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// Absent keeps what is stored; each id must be a widget the plugin declares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_live: Option<Vec<String>>,
}

/// An update and a disable clear `paused`; removing the plugin deletes the document.
pub struct PluginUiStateWrite;
impl Contract for PluginUiStateWrite {
    const CHANNEL: &'static str = "plugin.ui.set-state";
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginUiStateParams;
    type Result = PluginUiState;
}
