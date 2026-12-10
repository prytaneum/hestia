use std::sync::Arc;

use proto::access::{EntryAccess, JobAccess};
use serde_json::Value;

use super::calls::HostCalls;
use super::chain::Chain;
use super::error::plugin_error;
use crate::entries::Entries;
use crate::runtime::{GuestError, PluginLog};

pub(crate) struct Link {
    pub calls: Arc<dyn HostCalls>,
    pub chain: Chain,
    pub permission: Option<&'static str>,
    pub log: PluginLog,
    pub site: (&'static str, &'static str),
    pub entries: Entries,
    /// A UI module's call waits at most its contract's `TIMEOUT`; a WASM call has its own budget.
    pub limited: bool,
}

impl Link {
    pub fn in_scope(&self, entry: &str) -> bool {
        self.entries.refused(&[entry.to_owned()]).is_none()
    }

    fn refused(&self, info: proto::error::ErrorInfo) -> GuestError {
        let error = plugin_error(info, self.permission);
        if let GuestError::Denied(permission) = &error {
            self.log.denied(self.site.0, self.site.1, permission);
        }
        error
    }

    pub async fn call<C: EntryAccess>(&self, params: &C::Params) -> Result<C::Result, GuestError> {
        let touched = C::touches(params);
        let reply = self
            .calls
            .call(&self.chain, C::CHANNEL, encode(params)?, &touched);
        let reply = match self.limited {
            true => tokio::time::timeout(C::TIMEOUT, reply)
                .await
                .map_err(|_| GuestError::Failed(format!("{} timed out", C::CHANNEL)))?,
            false => reply.await,
        }
        .map_err(|info| self.refused(info))?;
        let result: C::Result = decode(reply)?;
        self.calls.created(&self.chain, &C::creates(&result)).await;
        Ok(result)
    }
}

/// A link whose adapter waits for a job. Only it can `run_job`, so `State::link_long` is where an
/// adapter's `@long` tag in the WIT is stated and checked.
pub(crate) struct Long(pub(crate) Link);

impl std::ops::Deref for Long {
    type Target = Link;

    fn deref(&self) -> &Link {
        &self.0
    }
}

impl Long {
    pub async fn run_job<C: JobAccess>(&self, params: &C::Params) -> Result<C::Done, GuestError> {
        let link = &self.0;
        let reply = link
            .calls
            .run_job(
                &link.chain,
                C::CHANNEL,
                encode(params)?,
                &C::touches(params),
            )
            .await
            .map_err(|info| link.refused(info))?;
        let done: C::Done = decode(reply)?;
        link.calls
            .created(&link.chain, &C::creates_done(&done))
            .await;
        Ok(done)
    }
}

fn encode<T: serde::Serialize>(value: &T) -> Result<Value, GuestError> {
    serde_json::to_value(value).map_err(|error| GuestError::Invalid(error.to_string()))
}

fn decode<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, GuestError> {
    serde_json::from_value(value).map_err(|error| GuestError::Failed(error.to_string()))
}
