use std::path::Path;

use common::download::Checksum;

#[derive(Debug, Clone)]
pub(crate) enum InstallPlan {
    Files(FileTree),
    Archive(Archive),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct FileTree {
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

#[derive(Debug, Clone)]
pub(crate) struct Archive {
    pub url: String,
    pub size: Option<u64>,
    pub checksum: Checksum,
    pub kind: ArchiveKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArchiveKind {
    TarGz,
    Zip,
}

impl ArchiveKind {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        let path = Path::new(name);
        let extension = |path: &Path| path.extension()?.to_str().map(str::to_ascii_lowercase);
        match extension(path)?.as_str() {
            "zip" => Some(Self::Zip),
            "tgz" => Some(Self::TarGz),
            "gz" if extension(Path::new(path.file_stem()?)).as_deref() == Some("tar") => {
                Some(Self::TarGz)
            }
            _ => None,
        }
    }

    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::TarGz => "tar.gz",
            Self::Zip => "zip",
        }
    }
}
