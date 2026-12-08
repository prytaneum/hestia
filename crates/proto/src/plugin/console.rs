use serde::{Deserialize, Serialize};

use crate::contract::Contract;
use crate::Empty;

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum ConsoleLevel {
    Debug,
    #[default]
    Info,
    Warn,
    Error,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiConsoleParams {
    pub plugin: String,
    pub level: ConsoleLevel,
    pub text: String,
}

/// A line of a UI module's worker console, for the plugin log. Written only in developer mode, at
/// most 20 lines a second and 2 KiB a line; the excess is dropped and counted in one line. Always
/// answers, so a module's console never fails a frame.
pub struct PluginUiConsole;
impl Contract for PluginUiConsole {
    const CHANNEL: &'static str = "plugin.ui.console";
    type Params = PluginUiConsoleParams;
    type Result = Empty;
}
