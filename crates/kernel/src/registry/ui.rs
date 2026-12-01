use std::collections::HashSet;

use proto::error::IoOp;
use proto::plugin::PluginUiState;

use super::{find, Kind, Plugins};
use crate::error::PluginError;

impl Plugins {
    pub fn ui_state(&self, id: &str) -> Result<PluginUiState, PluginError> {
        let slots = self.slots();
        match slots[find(&slots, id)?].kind {
            Kind::Builtin(_) => Ok(PluginUiState::default()),
            Kind::Guest(_) => Ok(self.store.ui_state(id)),
        }
    }

    pub async fn set_ui_state(
        &self,
        id: &str,
        paused: Option<bool>,
        keep_live: Option<Vec<String>>,
    ) -> Result<PluginUiState, PluginError> {
        let keep_live = {
            let slots = self.slots();
            match &slots[find(&slots, id)?].kind {
                Kind::Builtin(_) => return Err(PluginError::Builtin(id.to_owned())),
                Kind::Guest(guest) => keep_live
                    .map(|ids| {
                        let mut seen = HashSet::new();
                        let ids: Vec<String> = ids
                            .into_iter()
                            .filter(|id| seen.insert(id.clone()))
                            .collect();
                        match ids.iter().find(|widget| {
                            !guest.contributes.widgets.iter().any(|w| w.id == **widget)
                        }) {
                            Some(widget) => Err(PluginError::Arguments(format!(
                                "plugin '{id}' declares no widget '{widget}'"
                            ))),
                            None => Ok(ids),
                        }
                    })
                    .transpose()?,
            }
        };
        let (store, owned) = (self.store.clone(), id.to_owned());
        let state = tokio::task::spawn_blocking(move || {
            store.amend_ui(&owned, |state| {
                if let Some(paused) = paused {
                    state.paused = paused;
                }
                if let Some(keep_live) = keep_live {
                    state.keep_live = keep_live;
                }
            })
        })
        .await
        .map_err(|error| PluginError::io(IoOp::Write, error))??;
        tracing::info!(
            plugin = id,
            paused = state.paused,
            keep_live = state.keep_live.len(),
            "plugin UI state set"
        );
        Ok(state)
    }
}
