use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub(super) struct Package {
    pub download_url: String,
    pub name: String,
    pub package_uuid: String,
    pub java_version: Vec<u32>,
    pub distro_version: Vec<u32>,
    pub sha256_hash: Option<String>,
    pub hw_bitness: Option<u32>,
    pub lib_c_type: Option<String>,
}

impl Package {
    pub(super) fn version(&self) -> String {
        self.java_version
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }
}
