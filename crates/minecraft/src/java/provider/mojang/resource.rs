use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Resource {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}
