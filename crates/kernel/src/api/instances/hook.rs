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

/// The longest veto reason kept; the plugin's own text has no limit.
const REASON_MAX: usize = 200;

/// A granted program marked `wrapper` that the game's command runs through, as
/// the grant lists it. `program` is the file that was hashed, held: start the
/// game through [`HeldProgram::exec`] while it lives, never by `path`.
#[derive(Debug)]
pub struct Wrapper {
    pub path: String,
    pub args: Vec<String>,
    pub program: HeldProgram,
}

/// The plugin that stopped a launch, with its reason as the user sees it:
/// at most [`REASON_MAX`] characters, none of them control characters.
#[derive(Debug, PartialEq, Eq)]
pub struct Vetoed {
    pub plugin: String,
    pub reason: String,
}

/// What the plugins that hook `before-launch` came to: JVM arguments rendered
/// for the command line, the one wrapper the game runs through, and who vetoed.
#[derive(Debug, Default)]
pub struct Hooked {
    pub jvm: Vec<String>,
    pub wrapper: Option<Wrapper>,
    pub vetoed: Option<Vetoed>,
}

#[derive(Default)]
struct Folding {
    jvm: Vec<String>,
    wrapper: Option<Wrapper>,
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

/// What the plugin was granted, copied out of its store so the checks can wait.
struct Granted {
    plugin: String,
    jvm: Vec<String>,
    wrapper: Option<Option<Program>>,
    log: PluginLog,
}

/// Every setting is checked against the plugin's `jvm` grant and Hestia's rule
/// for it (one per name), and the wrapper against its `process:spawn` grant,
/// its `wrapper` mark and its pin, before any of it is taken: a plugin that asks
/// for one thing too many gets nothing.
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
                            match (&folding.wrapper, wrapper) {
                                (None, Some(wrapper)) => folding.wrapper = Some(wrapper),
                                (Some(_), Some(_)) => {
                                    tracing::warn!("a second launch wrapper was dropped; the game runs through one")
                                }
                                _ => {}
                            }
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
    /// launch of the instance with this stable id. `chain` is the plugins that
    /// led to the launch: one already in it is skipped at once, not left to
    /// wait on its own busy store.
    pub async fn before_launch(&self, instance: &str, chain: &Chain) -> Hooked {
        let hook = BeforeLaunch {
            instance: instance.to_owned(),
            folding: Mutex::default(),
        };
        let plugin = self.fold(&hook, chain).await;
        let Folding { jvm, wrapper, veto } = hook
            .folding
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        Hooked {
            jvm,
            wrapper,
            vetoed: plugin
                .zip(veto)
                .map(|(plugin, reason)| Vetoed { plugin, reason }),
        }
    }
}
