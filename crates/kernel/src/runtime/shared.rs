use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};

use super::quota::Quota;
use super::services::Services;
use super::settings::Files;
use super::wakeups::Wakeups;
use crate::api::HostCalls;
use crate::grant::Reserved;

pub(super) type Downloading = Arc<Mutex<HashMap<String, u64>>>;

#[derive(Clone)]
pub(super) struct Shared {
    pub services: Arc<dyn Services>,
    pub locks: Arc<Mutex<HashSet<(String, String)>>>,
    pub files: Arc<Files>,
    pub downloading: Downloading,
    pub mounted: Arc<Mutex<HashSet<String>>>,
    pub quota: Arc<Quota>,
    pub calls: Arc<OnceLock<Arc<dyn HostCalls>>>,
    // No connection may reach these however the endpoint is spelled.
    pub own: Arc<OnceLock<Reserved>>,
    pub wakeups: Arc<Wakeups>,
    pub notices: Arc<Wakeups>,
    pub developer: Arc<AtomicBool>,
    pub events: Arc<Wakeups>,
}

impl Shared {
    pub fn new(services: Arc<dyn Services>) -> Self {
        Shared {
            services,
            locks: Arc::default(),
            files: Arc::default(),
            downloading: Arc::default(),
            mounted: Arc::default(),
            quota: Arc::default(),
            calls: Arc::default(),
            own: Arc::default(),
            wakeups: Arc::default(),
            notices: Arc::default(),
            developer: Arc::default(),
            events: Arc::default(),
        }
    }
}
