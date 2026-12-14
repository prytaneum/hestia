use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct AssetIndex {
    pub objects: BTreeMap<String, AssetObject>,
    #[serde(default, rename = "virtual")]
    pub is_virtual: bool,
    #[serde(default)]
    pub map_to_resources: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct AssetObject {
    pub hash: String,
    pub size: u64,
}

impl AssetObject {
    pub(crate) fn relative(&self) -> Option<String> {
        let valid = self.hash.len() == 40 && self.hash.bytes().all(|byte| byte.is_ascii_hexdigit());
        valid.then(|| format!("{}/{}", &self.hash[..2], self.hash))
    }
}
