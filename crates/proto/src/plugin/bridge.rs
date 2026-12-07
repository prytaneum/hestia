use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::contract::{Contract, Topic};
use crate::Empty;

/// The `plugin-error` case a UI module sees, as it crosses the wire (`{ tag, val? }`).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "tag", content = "val", rename_all = "kebab-case")]
pub enum PluginFault {
    NotFound(String),
    Invalid(String),
    Denied(String),
    Unsupported,
    Offline,
    Upstream(String),
    Busy,
    Failed(String),
    Other(String),
}

/// What a call, a subscription or a request of a plugin's UI module answers: `value` on success,
/// else `error`. A plugin's own refusal is data here, not a failure of the channel.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiReply {
    #[cfg_attr(feature = "ts", ts(type = "unknown"))]
    pub value: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<PluginFault>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiPackagesResult {
    /// The WIT package versions this daemon serves a UI module, keyed by package name.
    #[cfg_attr(feature = "ts", ts(type = "Record<string, string>"))]
    pub packages: BTreeMap<String, String>,
}

/// What a module's hello is judged against: a module built against a package at the same `0.y`
/// line and a patch at or below the one served here is accepted.
pub struct PluginUiPackages;
impl Contract for PluginUiPackages {
    const CHANNEL: &'static str = "plugin.ui.packages";
    type Params = Empty;
    type Result = PluginUiPackagesResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiCallParams {
    /// The plugin whose grant the call runs under; the desktop names the frame's own.
    pub plugin: String,
    /// `hestia:<package>/<interface>`, without a version.
    pub interface: String,
    pub function: String,
    /// One wire value per parameter, in order.
    #[cfg_attr(feature = "ts", ts(type = "Array<unknown>"))]
    pub args: Vec<Value>,
}

/// Runs as the plugin: the same adapter and gate as a WASM import, then the interface must be
/// one a UI module may call and its package's permission must be granted. Arguments are capped at
/// 256 KiB, a plugin has 8 calls in flight and 50 a second (`busy` over it) and a function marked
/// `@long` waits in a pool of 2 of its own. A call waits as long as its function's `timeout` in the
/// generated table, which is at most this contract's: the wait of a `@long` function.
pub struct PluginUiCall;
impl Contract for PluginUiCall {
    const CHANNEL: &'static str = "plugin.ui.call";
    const TIMEOUT: Duration = Duration::from_secs(60 * 60);
    type Params = PluginUiCallParams;
    type Result = PluginUiReply;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiSubscribeParams {
    pub plugin: String,
    /// A topic interface, `hestia:<package>/on-<event>`, without a version.
    pub interface: String,
}

/// The answer's `value` is the subscription id. Admitted events then arrive as
/// [`PluginUiEvent`] on this connection alone, until the id is unsubscribed or the connection
/// closes.
pub struct PluginUiSubscribe;
impl Contract for PluginUiSubscribe {
    const CHANNEL: &'static str = "plugin.ui.subscribe";
    type Params = PluginUiSubscribeParams;
    type Result = PluginUiReply;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiUnsubscribeParams {
    pub id: String,
}

/// Only the connection that subscribed may end it; an unknown id is not an error.
pub struct PluginUiUnsubscribe;
impl Contract for PluginUiUnsubscribe {
    const CHANNEL: &'static str = "plugin.ui.unsubscribe";
    type Params = PluginUiUnsubscribeParams;
    type Result = Empty;
}

/// Sent to the subscribing connection alone. It has no `id`, so a subscriber that follows one
/// process never matches it.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiEvent {
    pub subscription: String,
    pub plugin: String,
    pub interface: String,
    /// The event in wire form.
    #[cfg_attr(feature = "ts", ts(type = "unknown"))]
    pub event: Value,
}
impl Topic for PluginUiEvent {
    const TOPIC: &'static str = "plugin.ui.event";
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiFetchParams {
    pub plugin: String,
    pub method: String,
    pub url: String,
    /// A name may repeat; the order is kept.
    pub headers: Vec<(String, String)>,
    /// Padded base64, at most 256 KiB decoded.
    pub body: String,
}

/// The `value` of the [`PluginUiReply`] a fetch answers.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiFetched {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    /// Padded base64, at most 10 MiB decoded.
    pub body: String,
}

/// An http(s) request made as the plugin through the policy of `wasi:http`: https to the hosts of
/// its `network:connect` grant, no address that is not public, no cookies and no credentials of
/// its own, and a redirect answered as it is. It takes a slot of the plugin's long-call pool and
/// waits 30 s at most; an answer over 10 MiB is refused, because it must fit one frame. The
/// answer's `value` is a [`PluginUiFetched`]; a refusal is `denied` naming `network:connect`.
pub struct PluginUiFetch;
impl Contract for PluginUiFetch {
    const CHANNEL: &'static str = "plugin.ui.fetch";
    const TIMEOUT: Duration = Duration::from_secs(45);
    type Params = PluginUiFetchParams;
    type Result = PluginUiReply;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUiRequestParams {
    pub plugin: String,
    /// The stable id of the entry the view is about; the plugin's `entries` scope must hold it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    pub name: String,
    /// JSON text, passed to the plugin as it is.
    pub args: String,
    /// The front-end's BCP 47 locale, which the plugin's `messages.text` reads first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

/// Asks the plugin's own WASM through its `ui-requests` export, within 10 s and as no job. The
/// answer's `value` is the JSON text it returned; a plugin without the export answers
/// `unsupported`.
pub struct PluginUiRequest;
impl Contract for PluginUiRequest {
    const CHANNEL: &'static str = "plugin.ui.request";
    type Params = PluginUiRequestParams;
    type Result = PluginUiReply;
}
