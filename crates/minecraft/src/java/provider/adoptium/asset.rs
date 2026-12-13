use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Asset {
    pub binary: Binary,
    pub release_name: String,
    pub version: Version,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Binary {
    pub package: Package,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Package {
    pub checksum: String,
    pub link: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Version {
    pub major: u32,
    pub openjdk_version: String,
}
