use std::sync::{Mutex, MutexGuard, PoisonError};

use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::servers::before_server_start::{GuestIndices, Verdict};
use super::bindings::hestia::servers::types::JvmSetting;
use super::table::PATCH;
use crate::api::reason::shown;
use crate::api::Chain;
use crate::grant::jvm::{self, JvmError};
use crate::registry::{Hook, Point};
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::{GuestError, State};
use crate::Plugins;

pub const BEFORE_SERVER_START: &str = "hestia:servers/before-server-start@0.1.0";

#[derive(Default)]
struct Folding {
    settings: Vec<Asked>,
    veto: Option<String>,
}

#[derive(Clone)]
struct Asked {
    name: String,
    value: Option<String>,
    token: String,
}

struct BeforeServerStart {
    server: [String; 1],
    folding: Mutex<Folding>,
}

impl BeforeServerStart {
    fn folding(&self) -> MutexGuard<'_, Folding> {
        self.folding.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn refusal(error: JvmError) -> GuestError {
    match error {
        JvmError::NotGranted(_) => GuestError::Denied(PATCH.to_owned()),
        other => GuestError::Invalid(other.to_string()),
    }
}

impl Extension for BeforeServerStart {
    fn budget(&self) -> Budget {
        Budget::Hook
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let hook = GuestIndices::new(pre)?.load(&mut *store, instance)?;
            let so_far: Vec<JvmSetting> = self
                .folding()
                .settings
                .iter()
                .map(|asked| JvmSetting {
                    name: asked.name.clone(),
                    value: asked.value.clone(),
                })
                .collect();
            let verdict = match hook
                .call_check(&mut *store, &self.server[0], &so_far)
                .await?
            {
                Ok(verdict) => verdict,
                Err(error) => return Ok(Err(error)),
            };
            match verdict {
                Verdict::Veto(reason) => self.folding().veto = Some(shown(&reason)),
                Verdict::Proceed(settings) => {
                    let granted = store.data().jvm_granted(PATCH);
                    let mut asked = Vec::with_capacity(settings.len());
                    for setting in settings {
                        match jvm::check(&granted, &setting.name, setting.value.as_deref()) {
                            Ok(token) => asked.push(Asked {
                                name: setting.name,
                                value: setting.value,
                                token,
                            }),
                            Err(error) => return Ok(Err(refusal(error))),
                        }
                    }
                    let mut folding = self.folding();
                    for setting in asked {
                        folding.settings.retain(|held| held.name != setting.name);
                        folding.settings.push(setting);
                    }
                }
            }
            Ok(Ok(()))
        })
    }
}

impl Point for BeforeServerStart {
    fn interface(&self) -> &'static str {
        BEFORE_SERVER_START
    }

    fn entries(&self) -> &[String] {
        &self.server
    }
}

impl Hook for BeforeServerStart {
    fn vetoed(&self) -> bool {
        self.folding().veto.is_some()
    }
}

/// `reason` is capped and has no control characters.
#[derive(Debug, PartialEq, Eq)]
pub struct Vetoed {
    pub plugin: String,
    pub reason: String,
}

/// `jvm` holds the arguments already checked against each plugin's grant and the allowlist; the
/// caller still validates them against the host and the server.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hooked {
    pub jvm: Vec<String>,
    pub vetoed: Option<Vetoed>,
}

impl Plugins {
    /// `server` is a stable id; only a plugin with that server in its entries scope is asked. A
    /// plugin already in `chain` is skipped at once rather than left waiting on its own busy store.
    pub async fn before_server_start(&self, server: &str, chain: &Chain) -> Hooked {
        let hook = BeforeServerStart {
            server: [server.to_owned()],
            folding: Mutex::default(),
        };
        let plugin = self.fold(&hook, chain).await;
        let Folding { settings, veto } = hook
            .folding
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        Hooked {
            jvm: settings.into_iter().map(|asked| asked.token).collect(),
            vetoed: plugin
                .zip(veto)
                .map(|(plugin, reason)| Vetoed { plugin, reason }),
        }
    }
}
