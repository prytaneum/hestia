use std::collections::BTreeMap;

use common::schema::{self, Document};
use serde::{Deserialize, Serialize};

use super::Store;
use crate::error::PluginError;

/// A page maps to its count; `None` is a dot.
type Badges = BTreeMap<String, Option<u32>>;

#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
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
        self.amend_document::<Saved>(id, |saved| change(&mut saved.pages))
            .map(|(_, changed)| changed)
    }
}
