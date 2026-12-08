use std::collections::BTreeMap;

use common::schema::{self, Document};
use serde::{Deserialize, Serialize};

use super::Store;
use crate::error::PluginError;

/// A page maps to its count; `None` is a dot.
type Badges = BTreeMap<String, Option<u32>>;

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    pages: Badges,
}

impl Document for Saved {
    const NAME: &'static str = "badges.json";
}

impl Store {
    pub fn badges(&self, id: &str) -> Badges {
        schema::load::<Saved>(&self.dir(id).join(Saved::NAME))
            .map(|saved| saved.pages)
            .unwrap_or_default()
    }

    pub fn amend_badges(
        &self,
        id: &str,
        change: impl FnOnce(&mut Badges),
    ) -> Result<bool, PluginError> {
        let _held = self.amending.lock().unwrap_or_else(|e| e.into_inner());
        let dir = self.dir(id);
        if !dir.is_dir() {
            return Err(PluginError::NotFound(id.to_owned()));
        }
        let path = dir.join(Saved::NAME);
        let mut pages = schema::try_load::<Saved>(&path)
            .map_err(PluginError::Load)?
            .map(|saved| saved.pages)
            .unwrap_or_default();
        let before = pages.clone();
        change(&mut pages);
        if pages == before {
            return Ok(false);
        }
        schema::save_private(&path, &Saved { pages }).map_err(PluginError::Save)?;
        Ok(true)
    }
}
