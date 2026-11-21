use std::sync::{Mutex, MutexGuard, PoisonError};

use proto::content::ContentKind;
use proto::error::EntryTarget;
use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::content::before_content_install::{
    Candidate as WitCandidate, GuestIndices, Request, Verdict,
};
use super::bindings::hestia::content::types as wit;
use crate::api::reason::shown;
use crate::api::Chain;
use crate::registry::{Hook, Point};
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::State;
use crate::Plugins;

pub(crate) const BEFORE_CONTENT_INSTALL: &str = "hestia:content/before-content-install@0.1.0";

/// One thing an install is about to write; `installed` marks an item the entry already holds that
/// the install replaces.
#[derive(Debug, Clone, Default)]
pub struct Candidate {
    pub source: String,
    pub project: String,
    pub version: String,
    pub url: String,
    pub filename: String,
    pub installed: bool,
}

/// What the hook is asked about: every item the install will write, once the host has resolved it.
#[derive(Debug, Clone)]
pub struct InstallCheck {
    pub entry: EntryTarget,
    pub kind: ContentKind,
    pub items: Vec<Candidate>,
}

/// `detail` is capped and has no control characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warned {
    pub plugin: String,
    pub detail: String,
}

/// `reason` is capped and has no control characters.
#[derive(Debug, PartialEq, Eq)]
pub struct Vetoed {
    pub plugin: String,
    pub reason: String,
}

/// The plugins' answer: what they warned about, and the first veto, which stops the install.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hooked {
    pub warnings: Vec<Warned>,
    pub vetoed: Option<Vetoed>,
}

#[derive(Default)]
struct Folding {
    warnings: Vec<Warned>,
    veto: Option<String>,
}

struct BeforeContentInstall {
    check: InstallCheck,
    entry: [String; 1],
    folding: Mutex<Folding>,
}

impl BeforeContentInstall {
    fn folding(&self) -> MutexGuard<'_, Folding> {
        self.folding.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl From<Candidate> for WitCandidate {
    fn from(candidate: Candidate) -> Self {
        WitCandidate {
            source: candidate.source,
            project: candidate.project,
            version: candidate.version,
            url: candidate.url,
            filename: candidate.filename,
            installed: candidate.installed,
        }
    }
}

impl Extension for BeforeContentInstall {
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
            let request = Request {
                entry: wit::Entry {
                    kind: self.check.entry.kind.into(),
                    id: self.entry[0].clone(),
                },
                kind: self.check.kind.into(),
                items: self.check.items.iter().cloned().map(Into::into).collect(),
            };
            let verdict = match hook.call_check(&mut *store, &request).await? {
                Ok(verdict) => verdict,
                Err(error) => return Ok(Err(error)),
            };
            match verdict {
                Verdict::Proceed => {}
                Verdict::Warn(text) => {
                    let plugin = store.data().plugin().to_owned();
                    self.folding().warnings.push(Warned {
                        plugin,
                        detail: shown(&text),
                    });
                }
                Verdict::Veto(text) => self.folding().veto = Some(shown(&text)),
            }
            Ok(Ok(()))
        })
    }
}

impl Point for BeforeContentInstall {
    fn interface(&self) -> &'static str {
        BEFORE_CONTENT_INSTALL
    }

    fn entries(&self) -> &[String] {
        &self.entry
    }
}

impl Hook for BeforeContentInstall {
    fn vetoed(&self) -> bool {
        self.folding().veto.is_some()
    }
}

impl Plugins {
    /// Only a plugin with `check.entry` in its entries scope is asked. A plugin already in
    /// `chain` is skipped at once rather than left waiting on its own busy store.
    pub async fn before_content_install(&self, check: InstallCheck, chain: &Chain) -> Hooked {
        let hook = BeforeContentInstall {
            entry: [check.entry.entry.clone()],
            check,
            folding: Mutex::default(),
        };
        let plugin = self.fold(&hook, chain).await;
        let Folding { warnings, veto } = hook
            .folding
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        Hooked {
            warnings,
            vetoed: plugin
                .zip(veto)
                .map(|(plugin, reason)| Vetoed { plugin, reason }),
        }
    }
}
