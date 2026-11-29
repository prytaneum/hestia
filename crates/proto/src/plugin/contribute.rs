use serde::{Deserialize, Serialize};

use crate::error::EntryKind;

/// Read from `plugin.toml` (`[[contributes.pages]]`, `actions`, `widgets`), so a front-end lists them without
/// starting plugin code. The manifest parses these types directly.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Contributes {
    pub pages: Vec<PageSpec>,
    pub actions: Vec<ActionSpec>,
    pub widgets: Vec<WidgetSpec>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PageSlot {
    #[default]
    Nav,
    Entry,
    Detail,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ContributeTarget {
    #[default]
    Library,
    Server,
    Instance,
}

/// `kind` is set exactly when `slot` is `entry`.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageSpec {
    pub id: String,
    pub title: String,
    pub slot: PageSlot,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<EntryKind>,
}

/// With a `command`, the action runs that command of the plugin; without one, a module handler serves it.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActionSpec {
    pub id: String,
    pub title: String,
    pub target: ContributeTarget,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidgetSpec {
    pub id: String,
    pub title: String,
    pub target: ContributeTarget,
}
