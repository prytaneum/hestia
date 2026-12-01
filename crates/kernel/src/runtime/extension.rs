use std::future::Future;
use std::pin::Pin;

use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::error::GuestError;
use super::host::State;

pub(crate) enum Budget {
    Event,
    Hook,
    Request,
}

pub(crate) type Outcome<'a> =
    Pin<Box<dyn Future<Output = wasmtime::Result<Result<(), GuestError>>> + Send + 'a>>;

pub(crate) trait Extension: Send + Sync {
    fn budget(&self) -> Budget;

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a>;
}
