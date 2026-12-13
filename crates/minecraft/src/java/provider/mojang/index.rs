use std::collections::HashMap;

use serde::Deserialize;

use super::resource::Resource;

pub(super) const URL: &str = "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

pub(super) type Index = HashMap<String, HashMap<String, Vec<Entry>>>;

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Entry {
    pub manifest: Resource,
    pub version: Version,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Version {
    pub name: String,
}

pub(super) fn is_runtime(component: &str) -> bool {
    component.starts_with("java-runtime-") || component.starts_with("jre-")
}

pub(super) fn major(version: &str) -> Option<u32> {
    let version = version.strip_prefix("1.").unwrap_or(version);
    let end = version
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(version.len());
    version[..end].parse().ok()
}
