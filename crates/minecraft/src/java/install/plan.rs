use common::download::Checksum;

#[derive(Debug, Clone, Default)]
pub(crate) struct InstallPlan {
    pub directories: Vec<String>,
    pub files: Vec<FileEntry>,
    pub links: Vec<LinkEntry>,
}

#[derive(Debug, Clone)]
pub(crate) struct FileEntry {
    pub path: String,
    pub url: String,
    pub size: u64,
    pub checksum: Checksum,
    pub executable: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct LinkEntry {
    pub path: String,
    pub target: String,
}
