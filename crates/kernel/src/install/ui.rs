use common::schema::{self, Document};
use proto::plugin::PluginUiState;
use serde::{Deserialize, Serialize};

use super::Store;
use crate::error::PluginError;

#[derive(Serialize, Deserialize, Default)]
#[serde(transparent)]
struct Saved(PluginUiState);

impl Document for Saved {
    const NAME: &'static str = "ui.json";
}

impl Store {
    pub fn ui_state(&self, id: &str) -> PluginUiState {
        schema::load::<Saved>(&self.dir(id).join(Saved::NAME))
            .map(|saved| saved.0)
            .unwrap_or_default()
    }

    pub fn amend_ui(
        &self,
        id: &str,
        change: impl FnOnce(&mut PluginUiState),
    ) -> Result<PluginUiState, PluginError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        let dir = self.dir(id);
        if !dir.is_dir() {
            return Err(PluginError::NotFound(id.to_owned()));
        }
        let mut state = self.ui_state(id);
        change(&mut state);
        schema::save_private(&dir.join(Saved::NAME), &Saved(state.clone()))
            .map_err(PluginError::Save)?;
        Ok(state)
    }

    pub fn clear_pause(&self, id: &str) {
        if !self.ui_state(id).paused {
            return;
        }
        match self.amend_ui(id, |state| state.paused = false) {
            Ok(_) => tracing::info!(plugin = id, "plugin UI resumed"),
            Err(error) => tracing::warn!(plugin = id, %error, "cannot clear the UI pause"),
        }
    }
}
