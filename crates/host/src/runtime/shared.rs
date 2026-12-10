use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};

use super::imports::settings::Files;
use super::limits::buckets::Buckets;
use super::limits::quota::Quota;
use super::limits::Limits;
use super::services::Services;
use crate::api::HostCalls;
use kernel::grant::Reserved;

pub(super) type Downloading = Arc<Mutex<HashMap<String, u64>>>;

/// What every call of a sandbox sees.
#[derive(Clone)]
pub(super) struct Shared {
    pub services: Arc<dyn Services>,
    pub locks: Arc<Mutex<HashSet<(String, String)>>>,
    pub files: Arc<Files>,
    pub downloading: Downloading,
    pub mounted: Arc<Mutex<HashSet<String>>>,
    pub quota: Arc<Quota>,
    pub calls: Arc<OnceLock<Arc<dyn HostCalls>>>,
    pub own: Arc<OnceLock<Reserved>>,
    pub wakeups: Arc<Buckets>,
    pub notices: Arc<Buckets>,
    pub developer: Arc<AtomicBool>,
    pub events: Arc<Buckets>,
}

impl Shared {
    pub fn new(services: Arc<dyn Services>, limits: &Limits) -> Self {
        Shared {
            services,
            locks: Arc::default(),
            files: Arc::default(),
            downloading: Arc::default(),
            mounted: Arc::default(),
            quota: Arc::new(Quota::new(limits.data_quota)),
            calls: Arc::default(),
            own: Arc::default(),
            wakeups: Arc::default(),
            notices: Arc::new(Buckets::new(
                limits.notice_burst,
                limits.notice_refill_per_second,
            )),
            developer: Arc::default(),
            events: Arc::new(Buckets::new(
                limits.event_burst,
                limits.event_refill_per_second,
            )),
        }
    }
}
