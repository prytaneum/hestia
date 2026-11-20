use std::sync::{Mutex, MutexGuard, PoisonError};

use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::instances::before_launch;
use super::bindings::hestia::instances::types::{Adjustment, Verdict};
use super::table::PATCH;
use crate::api::Chain;
use crate::grant::jvm;
use crate::registry::{Hook, Point};
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::{still_pinned, GuestError, State};
use crate::Plugins;
use proto::plugin::Program;

pub const BEFORE_LAUNCH: &str = "hestia:instances/before-launch@0.1.0";

const SPAWN: &str = "process:spawn";

/// A granted program the game's command runs through, as the grant lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrapper {
    pub path: String,
    pub args: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Vetoed {
    pub plugin: String,
    pub reason: String,
}

/// What the plugins that hook `before-launch` came to: JVM arguments rendered
/// for the command line, wrappers outermost first, and who vetoed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hooked {
    pub jvm: Vec<String>,
    pub wrappers: Vec<Wrapper>,
    pub vetoed: Option<Vetoed>,
}

#[derive(Default)]
struct Folding {
    jvm: Vec<String>,
    wrappers: Vec<Wrapper>,
    veto: Option<String>,
}

struct BeforeLaunch {
    instance: String,
    folding: Mutex<Folding>,
}

impl BeforeLaunch {
    fn folding(&self) -> MutexGuard<'_, Folding> {
        self.folding.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Every setting is checked against the plugin's `jvm` grant and Hestia's rule
/// for it, and the wrapper against its `process:spawn` grant and pin, before
/// any of it is taken: a plugin that asks for one thing too many gets nothing.
async fn accepted(
    granted: &[String],
    program: Option<Option<Program>>,
    adjustment: &Adjustment,
) -> Result<(Vec<String>, Option<Wrapper>), GuestError> {
    let jvm = adjustment
        .jvm
        .iter()
        .map(|setting| jvm::check(granted, &setting.name, setting.value.as_deref()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| GuestError::Invalid(error.to_string()))?;
    let wrapper = match program {
        None => None,
        Some(Some(program)) if still_pinned(&program).await => Some(Wrapper {
            path: program.path,
            args: program.args,
        }),
        Some(_) => return Err(GuestError::Denied(SPAWN.to_owned())),
    };
    Ok((jvm, wrapper))
}

impl Extension for BeforeLaunch {
    fn budget(&self) -> Budget {
        Budget::Hook
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        loaded: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let hook = before_launch::GuestIndices::new(pre)?.load(&mut *store, loaded)?;
            let verdict = match hook.call_check(&mut *store, &self.instance).await? {
                Ok(verdict) => verdict,
                Err(error) => return Ok(Err(error)),
            };
            match verdict {
                Verdict::Veto(reason) => self.folding().veto = Some(reason),
                Verdict::Proceed(adjustment) => {
                    let state = store.data();
                    let granted = state.jvm_granted(PATCH);
                    let program = adjustment
                        .wrapper
                        .as_deref()
                        .map(|path| state.granted_program(path));
                    match accepted(&granted, program, &adjustment).await {
                        Ok((jvm, wrapper)) => {
                            let mut folding = self.folding();
                            folding.jvm.extend(jvm);
                            folding.wrappers.extend(wrapper);
                        }
                        Err(error) => return Ok(Err(error)),
                    }
                }
            }
            Ok(Ok(()))
        })
    }
}

impl Point for BeforeLaunch {
    fn interface(&self) -> &'static str {
        BEFORE_LAUNCH
    }
}

impl Hook for BeforeLaunch {
    fn vetoed(&self) -> bool {
        self.folding().veto.is_some()
    }
}

impl Plugins {
    /// Runs `before-launch` over the plugins that export it, in id order, for a
    /// launch of the instance with this stable id.
    pub async fn before_launch(&self, instance: &str) -> Hooked {
        let hook = BeforeLaunch {
            instance: instance.to_owned(),
            folding: Mutex::default(),
        };
        let plugin = self.fold(&hook, &Chain::default()).await;
        let Folding {
            jvm,
            wrappers,
            veto,
        } = hook
            .folding
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        Hooked {
            jvm,
            wrappers,
            vetoed: plugin
                .zip(veto)
                .map(|(plugin, reason)| Vetoed { plugin, reason }),
        }
    }
}
