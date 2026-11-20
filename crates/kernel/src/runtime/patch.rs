use proto::plugin::Program;

use super::host::State;

impl State {
    pub(crate) fn plugin(&self) -> &str {
        &self.plugin
    }

    pub(crate) fn jvm_granted(&self, permission: &str) -> Vec<String> {
        self.reach
            .jvm
            .iter()
            .find(|(granted, _)| granted == permission)
            .map(|(_, settings)| settings.clone())
            .unwrap_or_default()
    }

    pub(crate) fn granted_wrapper(&self, path: &str) -> Option<Program> {
        self.reach
            .programs
            .iter()
            .find(|p| p.path == path && p.wrapper)
            .cloned()
    }
}
