use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::contract::Contract;

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiFrameParams {
    pub plugin: String,
    /// What `plugin.ui.bundle` answered; a package that no longer matches is refused.
    pub digest: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiFrameResult {
    /// The module's built entry script.
    pub entry: String,
}

/// What the desktop's `hestia-plugin` scheme builds a frame document from: the entry of the
/// stored package, read after it re-derives the digest the user approved.
pub struct PluginUiFrame;
impl Contract for PluginUiFrame {
    const CHANNEL: &'static str = "plugin.ui.frame";
    type Params = PluginUiFrameParams;
    type Result = PluginUiFrameResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiBundleParams {
    pub plugin: String,
    /// BCP 47; the catalogue falls back by RFC 4647, then to the plugin's default locale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct UiMessages {
    pub locale: String,
    pub messages: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiBundleResult {
    /// The bundle digest a frame of this package is loaded at.
    pub digest: String,
    pub messages: UiMessages,
    /// The plugin's default locale, where a key missing from `messages` is found.
    pub fallback: UiMessages,
}

/// What a host needs to start a plugin's frame: the digest to load it at and its catalogue.
pub struct PluginUiBundle;
impl Contract for PluginUiBundle {
    const CHANNEL: &'static str = "plugin.ui.bundle";
    type Params = PluginUiBundleParams;
    type Result = PluginUiBundleResult;
}
