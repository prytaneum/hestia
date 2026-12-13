use serde::Serialize;

use super::{Release, RuntimeId};

#[derive(Debug, Clone, Serialize)]
pub struct Update {
    pub runtime: RuntimeId,
    pub installed: String,
    pub available: Release,
}
