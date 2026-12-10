use std::future::Future;
use std::pin::Pin;
use std::sync::{Mutex, PoisonError};

use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::error::{GuestError, SandboxError};
use super::state::State;

pub(crate) enum Budget {
    Event,
    Hook,
    Request,
}

pub(crate) type Outcome<'a> =
    Pin<Box<dyn Future<Output = wasmtime::Result<Result<(), GuestError>>> + Send + 'a>>;

/// Where a call that is answered leaves what the guest said.
pub(crate) struct Kept<T>(Mutex<Option<T>>);

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Kept(Mutex::new(None))
    }
}

impl<T> Kept<T> {
    pub fn keep(&self, answer: Result<T, GuestError>) -> Result<(), GuestError> {
        answer.map(|answer| *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer))
    }

    pub fn into_inner(self) -> Option<T> {
        self.0.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    /// For a call that cannot succeed without answering.
    pub fn answered(self) -> Result<T, SandboxError> {
        self.into_inner()
            .ok_or_else(|| SandboxError::Load(wasmtime::format_err!("the guest answered nothing")))
    }
}

pub(crate) trait Extension: Send + Sync {
    fn budget(&self) -> Budget;

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a>;
}
