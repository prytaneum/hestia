use std::future::Future;

use crate::host::Host;
use crate::java::catalog::Cache;
use crate::java::install::InstallPlan;
use crate::java::{JavaError, Release, Vendor};

pub(crate) trait JavaProvider: Send + Sync + 'static {
    const VENDOR: Vendor;

    fn new(cache: Cache) -> Self;

    fn releases(
        &self,
        host: Host,
        major: u32,
    ) -> impl Future<Output = Result<Vec<Release>, JavaError>> + Send;

    fn plan(
        &self,
        host: Host,
        key: &str,
    ) -> impl Future<Output = Result<(Release, InstallPlan), JavaError>> + Send;
}
