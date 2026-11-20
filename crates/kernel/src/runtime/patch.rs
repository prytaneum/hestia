use proto::plugin::Program;

use super::host::State;
use super::launch::Program as Held;

impl State {
    /// The `jvm` settings the plugin was granted under `permission`.
    pub(crate) fn jvm_granted(&self, permission: &str) -> Vec<String> {
        self.reach
            .jvm
            .iter()
            .find(|(granted, _)| granted == permission)
            .map(|(_, settings)| settings.clone())
            .unwrap_or_default()
    }

    /// The program the plugin was granted at `path`; a plugin without
    /// `process:spawn` has none.
    pub(crate) fn granted_program(&self, path: &str) -> Option<Program> {
        self.reach.programs.iter().find(|p| p.path == path).cloned()
    }
}

/// Whether the file is still the one the user approved.
pub(crate) async fn still_pinned(program: &Program) -> bool {
    let (file, pinned) = (program.path.clone(), program.sha256.clone());
    let verified = tokio::task::spawn_blocking(move || Held::verify(&file, &pinned)).await;
    let pinned = matches!(verified, Ok(Ok(Some(_))));
    if !pinned {
        tracing::warn!(
            program = program.path,
            "program differs from the one approved; refused"
        );
    }
    pinned
}
