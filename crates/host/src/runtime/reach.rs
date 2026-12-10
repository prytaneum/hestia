use proto::plugin::{Grant, Program, ScopeKind};

use crate::entries::Entries;
use crate::vetting::Policy;
use kernel::grant::tables::kernel::{IPC, NETWORK, SPAWN};
use kernel::vetting::Hosts;

pub(crate) struct Reach {
    pub policy: Policy,
    pub programs: Vec<Program>,
    pub endpoints: Vec<String>,
    pub jvm: Vec<(String, Vec<String>)>,
    pub paths: Vec<(String, Vec<String>)>,
    pub granted: Vec<String>,
    pub entries: Entries,
}

impl Default for Reach {
    fn default() -> Self {
        Reach {
            policy: Policy::new(Hosts::none()),
            programs: Vec::new(),
            endpoints: Vec::new(),
            jvm: Vec::new(),
            paths: Vec::new(),
            granted: Vec::new(),
            entries: Entries::default(),
        }
    }
}

fn scope_of(scopes: &[(String, Vec<String>)], permission: &str) -> Vec<String> {
    scopes
        .iter()
        .find(|(granted, _)| granted == permission)
        .map(|(_, values)| values.clone())
        .unwrap_or_default()
}

impl Reach {
    pub fn of(grant: &Grant) -> Self {
        let mut reach = Reach {
            granted: grant
                .permissions
                .iter()
                .map(|p| p.permission.clone())
                .collect(),
            ..Reach::default()
        };
        for granted in &grant.permissions {
            let Some(scope) = &granted.scope else {
                continue;
            };
            match (granted.permission.as_str(), scope.kind) {
                (NETWORK, ScopeKind::Hosts) => match Hosts::new(&scope.values, &scope.unhashed) {
                    Ok(hosts) => reach.policy = Policy::new(hosts),
                    Err(error) => {
                        tracing::warn!(%error, "granted hosts are not valid; none are reachable")
                    }
                },
                (SPAWN, ScopeKind::Programs) => reach.programs = scope.programs.clone(),
                (IPC, ScopeKind::Endpoints) => reach.endpoints = scope.values.clone(),
                (permission, ScopeKind::Jvm) => reach
                    .jvm
                    .push((permission.to_owned(), scope.values.clone())),
                (permission, ScopeKind::Paths) => reach
                    .paths
                    .push((permission.to_owned(), scope.values.clone())),
                _ => {}
            }
        }
        reach
    }

    pub fn holds(&self, permission: &str) -> bool {
        self.granted.iter().any(|held| held == permission)
    }

    pub fn jvm_granted(&self, permission: &str) -> Vec<String> {
        scope_of(&self.jvm, permission)
    }

    pub fn paths_granted(&self, permission: &str) -> Vec<String> {
        scope_of(&self.paths, permission)
    }

    pub fn wrapper(&self, path: &str) -> Option<Program> {
        self.programs
            .iter()
            .find(|p| p.path == path && p.wrapper)
            .cloned()
    }
}
