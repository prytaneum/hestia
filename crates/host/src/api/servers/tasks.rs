use proto::server::TaskAction;

use crate::Plugins;
use kernel::grant::tables::servers::{BACKUP, CONSOLE, CONTROL, RESTORE};

pub(super) fn needs(action: TaskAction) -> &'static [&'static str] {
    match action {
        TaskAction::Restart => &[CONTROL],
        TaskAction::Command => &[CONSOLE],
        TaskAction::Backup => &[BACKUP, RESTORE],
    }
}

impl Plugins {
    /// Whether a task `plugin` saved may still run: the plugin is installed and enabled, holds
    /// every permission the action uses and has `server` (a stable id) in its entries scope.
    pub fn may_run_task(&self, plugin: &str, server: &str, action: TaskAction) -> bool {
        self.holds_for(plugin, needs(action), server)
    }
}
