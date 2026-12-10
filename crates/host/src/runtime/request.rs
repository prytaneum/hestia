use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::kernel::ui_requests;
use super::extension::{Budget, Extension, Kept, Outcome};
use super::state::Call;
use super::{Entry, Loaded, Sandbox, SandboxError, State};

struct Request<'a> {
    indices: &'a ui_requests::GuestIndices,
    entry: Option<&'a str>,
    name: &'a str,
    args: &'a str,
    answer: Kept<String>,
}

impl Extension for Request<'_> {
    fn budget(&self) -> Budget {
        Budget::Request
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        _: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let guest = self.indices.load(&mut *store, instance)?;
            let answer = guest
                .call_request(&mut *store, self.entry, self.name, self.args)
                .await?;
            Ok(self.answer.keep(answer))
        })
    }
}

impl Sandbox {
    /// Asks the plugin's own WASM on behalf of its UI module; the answer is JSON. A component
    /// without `ui-requests` answers `Unprovided`.
    pub async fn request(
        &self,
        loaded: &Loaded,
        locale: Option<String>,
        entry: Option<&str>,
        name: &str,
        args: &str,
    ) -> Result<String, SandboxError> {
        let Some(indices) = &loaded.ui_requests else {
            return Err(SandboxError::Unprovided("ui-requests"));
        };
        let request = Request {
            indices,
            entry,
            name,
            args,
            answer: Kept::default(),
        };
        let call = Call {
            locale,
            ..Call::default()
        };
        let budget = self.limits.request_timeout;
        self.run(loaded, budget, call, Entry::Extension(&request))
            .await?;
        Ok(request.answer.into_inner().unwrap_or_default())
    }
}
