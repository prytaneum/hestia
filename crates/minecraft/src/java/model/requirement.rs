use serde::{Deserialize, Serialize};

use super::{RuntimeId, Vendor};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    pub component: Option<String>,
    #[serde(rename = "majorVersion")]
    pub major: u32,
}

impl Requirement {
    pub(crate) fn preferred_id(&self) -> Option<RuntimeId> {
        self.component
            .as_deref()
            .map(|component| RuntimeId::managed(Vendor::Mojang, component))
    }
}
