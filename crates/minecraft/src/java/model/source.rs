use serde::Serialize;

use super::Vendor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "vendor", rename_all = "snake_case")]
pub enum Source {
    Managed(Vendor),
    Custom,
    Detected,
}
