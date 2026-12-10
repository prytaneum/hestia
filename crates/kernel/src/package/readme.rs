use std::path::Path;

use crate::manifest::{is_file_key, Manifest, ManifestError, README_EXTENSIONS};

/// The name it has in a package and under `plugins/<id>/`, whatever the manifest calls it.
pub const FILE_NAME: &str = "README.md";
pub const MAX_BYTES: u64 = 64 << 10;

#[derive(Debug, thiserror::Error)]
pub enum ReadmeError {
    #[error(transparent)]
    Key(#[from] ManifestError),
    #[error("the readme is larger than {MAX_BYTES} bytes")]
    TooLarge,
    #[error("the readme is not UTF-8 text")]
    NotText,
    #[error("the readme {0} is not a regular file")]
    NotAFile(String),
    #[error("cannot read the readme {file}: {detail}")]
    Unreadable { file: String, detail: String },
    #[error("plugin.toml names the readme '{0}', which the package does not carry")]
    Missing(String),
    #[error("the package carries a readme that plugin.toml does not name")]
    Unnamed,
}

/// Markdown the author wrote; a client renders it as untrusted text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readme(String);

impl Readme {
    pub fn new(bytes: Vec<u8>) -> Result<Self, ReadmeError> {
        if bytes.len() as u64 > MAX_BYTES {
            return Err(ReadmeError::TooLarge);
        }
        String::from_utf8(bytes)
            .map(Readme)
            .map_err(|_| ReadmeError::NotText)
    }

    pub fn text(&self) -> &str {
        &self.0
    }

    pub fn bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// The readme an installed plugin's directory holds.
    pub fn installed(dir: &Path) -> Result<Option<Self>, ReadmeError> {
        let path = dir.join(FILE_NAME);
        if path.symlink_metadata().is_err() {
            return Ok(None);
        }
        Readme::checked(&path, common::fsys::read_regular(&path, MAX_BYTES)).map(Some)
    }

    /// The file `plugin.toml` names, which no link on its path may leave `dir` to reach.
    pub fn project(dir: &Path, manifest: &Manifest) -> Result<Option<Readme>, ReadmeError> {
        let Some(key) = &manifest.readme else {
            return Ok(None);
        };
        if !is_file_key(key, README_EXTENSIONS) {
            return Err(ManifestError::Readme(key.clone()).into());
        }
        let relative = Path::new(key);
        Readme::checked(
            &dir.join(relative),
            common::fsys::read_regular_beneath(dir, relative, MAX_BYTES),
        )
        .map(Some)
    }

    /// Whether the manifest names a readme exactly when the package carries one.
    pub fn agree(manifest: &Manifest, readme: Option<&Readme>) -> Result<(), ReadmeError> {
        match (&manifest.readme, readme) {
            (Some(key), None) => Err(ReadmeError::Missing(key.clone())),
            (None, Some(_)) => Err(ReadmeError::Unnamed),
            _ => Ok(()),
        }
    }

    fn checked(path: &Path, read: std::io::Result<Option<Vec<u8>>>) -> Result<Self, ReadmeError> {
        let file = path.display().to_string();
        match read {
            Ok(Some(bytes)) => Readme::new(bytes),
            Ok(None) => Err(ReadmeError::NotAFile(file)),
            Err(error) => Err(ReadmeError::Unreadable {
                file,
                detail: error.to_string(),
            }),
        }
    }
}
