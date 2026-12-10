use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::wire::Scope;

/// How long a call waits for its reply unless its contract says otherwise.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// Binds a channel string to its request/response payload types.
pub trait Contract {
    const CHANNEL: &'static str;
    /// `cargo xtask channels` reads an override as
    /// `Duration::from_secs(<int> [* <int>]…)` into the front-end's table, so
    /// keep that form.
    const TIMEOUT: Duration = DEFAULT_TIMEOUT;
    /// The daemon publishes it as a [`ChangedEvent`](crate::wire::ChangedEvent)
    /// after the call succeeds; a job reports on the `job` topic instead.
    const CHANGES: Option<Scope> = None;
    /// Every owner must be enabled, else `plugin_disabled` names the first that
    /// is off; empty is the kernel's own.
    const OWNERS: &'static [&'static str] = &[];
    type Params: Serialize + DeserializeOwned;
    type Result: Serialize + DeserializeOwned;
}

/// A topic string for an unsolicited daemon→client event; the implementing type
/// is its own payload.
pub trait Topic {
    const TOPIC: &'static str;
}

/// An empty payload: `{}` on the wire.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
pub struct Empty {}
