use std::future::Future;
use std::pin::Pin;

use super::JavaProvider;
use crate::host::Host;
use crate::java::install::InstallPlan;
use crate::java::{JavaError, Release, Vendor};

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub(super) trait ErasedProvider: Send + Sync {
    fn vendor(&self) -> Vendor;

    fn releases(&self, host: Host, major: u32) -> BoxFuture<'_, Result<Vec<Release>, JavaError>>;

    fn plan<'a>(
        &'a self,
        host: Host,
        key: &'a str,
    ) -> BoxFuture<'a, Result<(Release, InstallPlan), JavaError>>;
}

impl<P: JavaProvider> ErasedProvider for P {
    fn vendor(&self) -> Vendor {
        P::VENDOR
    }

    fn releases(&self, host: Host, major: u32) -> BoxFuture<'_, Result<Vec<Release>, JavaError>> {
        Box::pin(JavaProvider::releases(self, host, major))
    }

    fn plan<'a>(
        &'a self,
        host: Host,
        key: &'a str,
    ) -> BoxFuture<'a, Result<(Release, InstallPlan), JavaError>> {
        Box::pin(JavaProvider::plan(self, host, key))
    }
}
