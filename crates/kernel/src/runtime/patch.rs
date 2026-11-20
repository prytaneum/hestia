use proto::plugin::Program;

use super::host::State;

fn scope_of(scopes: &[(String, Vec<String>)], permission: &str) -> Vec<String> {
    scopes
        .iter()
        .find(|(granted, _)| granted == permission)
        .map(|(_, values)| values.clone())
        .unwrap_or_default()
}

impl State {
    pub(crate) fn plugin(&self) -> &str {
        &self.plugin
    }

    pub(crate) fn jvm_granted(&self, permission: &str) -> Vec<String> {
        scope_of(&self.reach.jvm, permission)
    }

    pub(crate) fn paths_granted(&self, permission: &str) -> Vec<String> {
        scope_of(&self.reach.paths, permission)
    }

    pub(crate) fn holds(&self, permission: &str) -> bool {
        self.reach.granted.iter().any(|held| held == permission)
    }

    pub(crate) fn granted_wrapper(&self, path: &str) -> Option<Program> {
        self.reach
            .programs
            .iter()
            .find(|p| p.path == path && p.wrapper)
            .cloned()
    }
}
