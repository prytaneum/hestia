use crate::runtime::bindings::hestia::kernel::badge::{self, Badge};
use crate::runtime::bindings::hestia::kernel::types::PluginError;
use crate::runtime::state::State;

const BADGES_PER_CALL: usize = 5;

impl badge::Host for State {
    async fn set_badge(&mut self, page: String, badge: Option<Badge>) -> Result<(), PluginError> {
        if self.drawn.badges >= BADGES_PER_CALL || !self.shared.notices.spend(&self.plugin) {
            return Err(PluginError::Busy);
        }
        self.drawn.badges += 1;
        self.shared
            .services
            .set_badge(&self.plugin, &page, badge)
            .await
    }
}
