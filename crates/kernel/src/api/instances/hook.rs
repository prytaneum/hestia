use std::collections::HashSet;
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
use crate::runtime::{verified, GuestError, HeldProgram, PluginLog, State, SPAWN};
use crate::Plugins;
use proto::plugin::Program;

pub const BEFORE_LAUNCH: &str = "hestia:instances/before-launch@0.1.0";

const REASON_MAX: usize = 200;

/// Run `program`, the hashed file held, never `path`: the outermost through
/// [`HeldProgram::exec`], inner ones named by [`HeldProgram::argv`].
#[derive(Debug)]
pub struct Wrapper {
    pub path: String,
    pub args: Vec<String>,
    pub program: HeldProgram,
}

/// `reason` is capped and has no control characters.
#[derive(Debug, PartialEq, Eq)]
pub struct Vetoed {
    pub plugin: String,
    pub reason: String,
}

/// `wrappers` are in plugin-id order, the first outermost.
#[derive(Debug, Default)]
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

struct Granted {
    plugin: String,
    jvm: Vec<String>,
    wrapper: Option<Option<Program>>,
    log: PluginLog,
}

async fn accepted(
    granted: Granted,
    adjustment: &Adjustment,
) -> Result<(Vec<String>, Option<Wrapper>), GuestError> {
    let mut named = HashSet::new();
    if !adjustment
        .jvm
        .iter()
        .all(|setting| named.insert(&setting.name))
    {
        return Err(GuestError::Invalid(
            "a launch hook names each JVM setting at most once".into(),
        ));
    }
    let jvm = adjustment
        .jvm
        .iter()
        .map(|setting| jvm::check(&granted.jvm, &setting.name, setting.value.as_deref()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| GuestError::Invalid(error.to_string()))?;
    let Some(requested) = granted.wrapper else {
        return Ok((jvm, None));
    };
    let wrapper = match requested {
        Some(program) => verified(&granted.plugin, &program)
            .await
            .map(|held| Wrapper {
                path: program.path,
                args: program.args,
                program: held,
            }),
        None => None,
    };
    match wrapper {
        Some(wrapper) => Ok((jvm, Some(wrapper))),
        None => {
            granted
                .log
                .denied("hestia:instances/before-launch", "check", SPAWN);
            Err(GuestError::Denied(SPAWN.to_owned()))
        }
    }
}

fn shown(reason: &str) -> String {
    reason
        .chars()
        .filter(|c| !c.is_control())
        .take(REASON_MAX)
        .collect()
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
                Verdict::Veto(reason) => self.folding().veto = Some(shown(&reason)),
                Verdict::Proceed(adjustment) => {
                    let state = store.data();
                    let granted = Granted {
                        plugin: state.plugin().to_owned(),
                        jvm: state.jvm_granted(PATCH),
                        wrapper: adjustment
                            .wrapper
                            .as_deref()
                            .map(|path| state.granted_wrapper(path)),
                        log: state.log.clone(),
                    };
                    match accepted(granted, &adjustment).await {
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
    /// `instance` is a stable id. A plugin already in `chain` is skipped at
    /// once rather than left waiting on its own busy store.
    pub async fn before_launch(&self, instance: &str, chain: &Chain) -> Hooked {
        let hook = BeforeLaunch {
            instance: instance.to_owned(),
            folding: Mutex::default(),
        };
        let plugin = self.fold(&hook, chain).await;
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
