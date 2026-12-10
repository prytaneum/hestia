use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_LENGTH};
use reqwest::{Body, Method};
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::{sleep_until, timeout_at, Instant};

use super::exchange::{exchange, Unsent};
use super::limits::buckets::Buckets;
use super::limits::MemoryCap;
use super::reach::Reach;
use super::state::{Call, State};
use super::{GuestError, Sandbox};
use crate::api::Chain;
use crate::vetting::{read, Failure, Limits};
use kernel::vetting::Refusal;

const PERMISSION: &str = "network:connect";
const SHORT_CALLS: usize = 8;
const LONG_CALLS: usize = 2;
const CALLS_PER_SECOND: f64 = 50.0;
pub(crate) const SUBSCRIPTIONS_PER_CONNECTION: usize = 64;

struct Pools {
    short: Arc<Semaphore>,
    long: Arc<Semaphore>,
}

pub(super) struct UiCalls {
    rate: Buckets,
    pools: Mutex<HashMap<String, Arc<Pools>>>,
}

impl Default for UiCalls {
    fn default() -> Self {
        UiCalls {
            rate: Buckets::new(CALLS_PER_SECOND, CALLS_PER_SECOND),
            pools: Mutex::default(),
        }
    }
}

impl UiCalls {
    fn pools(&self, plugin: &str) -> Arc<Pools> {
        self.pools
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(plugin.to_owned())
            .or_insert_with(|| {
                Arc::new(Pools {
                    short: Arc::new(Semaphore::new(SHORT_CALLS)),
                    long: Arc::new(Semaphore::new(LONG_CALLS)),
                })
            })
            .clone()
    }

    fn admit(&self, plugin: &str, long: bool) -> Option<OwnedSemaphorePermit> {
        let pools = self.pools(plugin);
        let pool = if long { &pools.long } else { &pools.short };
        let slot = pool.clone().try_acquire_owned().ok()?;
        self.rate.spend(plugin).then_some(slot)
    }

    async fn wait(
        &self,
        plugin: &str,
        long: bool,
        deadline: Instant,
    ) -> Option<OwnedSemaphorePermit> {
        let pools = self.pools(plugin);
        let pool = if long { &pools.long } else { &pools.short };
        let slot = timeout_at(deadline, pool.clone().acquire_owned())
            .await
            .ok()?
            .ok()?;
        loop {
            let Err(pause) = self.rate.take(plugin) else {
                return Some(slot);
            };
            let ready = Instant::now() + pause;
            if ready > deadline {
                return None;
            }
            sleep_until(ready).await;
        }
    }
}

impl Sandbox {
    pub(crate) fn spend_ui_call(&self, plugin: &str) -> bool {
        self.ui.rate.spend(plugin)
    }

    /// Waits, at most `wait`, for a slot and a rate token of the pool a refused call is refused
    /// from. Dropping the future gives back whatever it holds.
    pub(crate) async fn wait_ui(
        &self,
        plugin: &str,
        long: bool,
        wait: Duration,
    ) -> Option<OwnedSemaphorePermit> {
        let slot = self.ui.wait(plugin, long, Instant::now() + wait).await;
        if slot.is_none() {
            tracing::warn!(plugin, long, "a UI image waited out its pool or rate");
        }
        slot
    }

    /// `args` and the answer are in serde's shape of the bindings, not the wire's.
    pub(crate) async fn call_ui(
        &self,
        plugin: &str,
        reach: Arc<Reach>,
        long: bool,
        site: (&str, &str),
        args: Vec<Value>,
    ) -> Result<Value, GuestError> {
        let Some(_slot) = self.ui.admit(plugin, long) else {
            tracing::warn!(plugin, long, "a UI call over its pool or rate");
            return Err(GuestError::Busy);
        };
        let chain = Chain::default()
            .enter(plugin)
            .map_err(|error| GuestError::Failed(error.to_string()))?;
        let call = Call {
            person: true,
            ui: true,
            chain,
            ..Call::default()
        };
        let mut state = State::new(
            plugin,
            self.online.load(Ordering::Relaxed),
            MemoryCap::new(self.limits.memory_bytes),
            self.shared.clone(),
            call,
            reach,
        );
        crate::api::dispatch(&mut state, site.0, site.1, args).await
    }

    /// A long call, so a slow upstream never holds one of the plugin's short slots.
    pub(crate) async fn fetch_ui(
        &self,
        plugin: &str,
        reach: &Reach,
        request: FetchRequest,
    ) -> Result<FetchAnswer, GuestError> {
        let Some(_slot) = self.ui.admit(plugin, true) else {
            tracing::warn!(plugin, "a UI fetch over its pool or rate");
            return Err(GuestError::Busy);
        };
        if !self.online.load(Ordering::Relaxed) {
            tracing::info!(plugin, "plugin request refused while offline");
            return Err(GuestError::Offline);
        }
        let invalid = |what: &str| GuestError::Invalid(what.to_owned());
        let method =
            Method::from_bytes(request.method.as_bytes()).map_err(|_| invalid("method"))?;
        if !request.body.is_empty() && matches!(method, Method::GET | Method::HEAD) {
            return Err(invalid("a GET or HEAD request has no body"));
        }
        let mut headers = HeaderMap::new();
        for (name, value) in &request.headers {
            let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| invalid("headers"))?;
            if name == CONTENT_LENGTH {
                return Err(invalid("headers"));
            }
            let value = HeaderValue::from_str(value).map_err(|_| invalid("headers"))?;
            headers.append(name, value);
        }
        let body = (!request.body.is_empty()).then(|| Body::from(request.body));
        let limits = Limits::UI_FETCH;
        let response = exchange(plugin, reach, method, &request.url, headers, body, limits)
            .await
            .map_err(|unsent| match unsent {
                Unsent::Refused(Refusal::BadUrl) => invalid("url"),
                Unsent::ForbiddenHeader => invalid("headers"),
                Unsent::Refused(_) | Unsent::NonPublic => GuestError::Denied(PERMISSION.to_owned()),
                Unsent::Timeout => GuestError::Upstream("the request timed out".into()),
                Unsent::Connect => GuestError::Upstream("cannot connect".into()),
                Unsent::Protocol => GuestError::Upstream("the answer is not valid HTTP".into()),
            })?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
            .collect();
        let body = read(response, limits)
            .await
            .map_err(|failure| match failure {
                Failure::Refused(refusal) => GuestError::Failed(refusal.to_string()),
                Failure::Send(error) => GuestError::Upstream(error.without_url().to_string()),
            })?;
        Ok(FetchAnswer {
            status,
            headers,
            body,
        })
    }
}

pub(crate) struct FetchRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub(crate) struct FetchAnswer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
