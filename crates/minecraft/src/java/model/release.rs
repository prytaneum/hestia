use serde::Serialize;

use super::{RuntimeId, Vendor};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Release {
    pub id: RuntimeId,
    pub vendor: Vendor,
    pub major: u32,
    pub version: String,
    pub revision: String,
}
