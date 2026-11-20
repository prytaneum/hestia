use proto::plugin::Program;

use super::host::State;

impl State {
    pub(crate) fn plugin(&self) -> &str {
        &self.plugin
    }

    /// The `jvm` settings the plugin was granted under `permission`.
    pub(crate) fn jvm_granted(&self, permission: &str) -> Vec<String> {
        self.reach
            .jvm
            .iter()
            .find(|(granted, _)| granted == permission)
            .map(|(_, settings)| settings.clone())
            .unwrap_or_default()
    }

    /// The program the plugin was granted at `path` and marked a wrapper of
    /// the game; a plugin without `process:spawn` has none.
    pub(crate) fn granted_wrapper(&self, path: &str) -> Option<Program> {
        self.reach
            .programs
            .iter()
            .find(|p| p.path == path && p.wrapper)
            .cloned()
    }
}
