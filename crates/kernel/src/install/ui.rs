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
        let path = dir.join(Saved::NAME);
        let mut state = schema::try_load::<Saved>(&path)
            .map_err(PluginError::Load)?
            .map(|saved| saved.0)
            .unwrap_or_default();
        change(&mut state);
        schema::save_private(&path, &Saved(state.clone())).map_err(PluginError::Save)?;
        Ok(state)
    }

    /// Clears the pause and drops `keep_live` ids the plugin no longer declares; `None` keeps them all.
    pub fn reset_ui(&self, id: &str, declared: Option<&[String]>) {
        let keeps = |widget: &String| declared.is_none_or(|ids| ids.contains(widget));
        let state = self.ui_state(id);
        if !state.paused && state.keep_live.iter().all(keeps) {
            return;
        }
        let amended = self.amend_ui(id, |state| {
            state.paused = false;
            state.keep_live.retain(keeps);
        });
        match amended {
            Ok(_) => tracing::info!(plugin = id, "plugin UI reset"),
            Err(error) => tracing::warn!(plugin = id, %error, "cannot reset the plugin UI state"),
        }
    }
}
