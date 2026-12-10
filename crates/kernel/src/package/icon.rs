use std::path::Path;

use common::raster::{self, Format, RasterError};

use crate::manifest::{is_file_key, Manifest, ManifestError, ICON_EXTENSIONS};

const PNG: &str = "icon.png";
const WEBP: &str = "icon.webp";
/// The names an icon has in a package and under `plugins/<id>/`.
pub const FILE_NAMES: [&str; 2] = [PNG, WEBP];

#[derive(Debug, thiserror::Error)]
pub enum IconError {
    #[error("the icon is refused: {0}")]
    Image(#[from] RasterError),
    #[error(transparent)]
    Key(#[from] ManifestError),
    #[error("the package carries both icon.png and icon.webp")]
    Both,
    #[error("the icon {0} is not a regular file")]
    NotAFile(String),
    #[error("cannot read the icon {file}: {detail}")]
    Unreadable { file: String, detail: String },
    #[error("plugin.toml names the icon '{0}', which the package does not carry")]
    Missing(String),
    #[error("the package carries an icon that plugin.toml does not name")]
    Unnamed,
    #[error("plugin.toml names the icon '{0}', which is not that kind of image")]
    Format(String),
}

/// An image that passed the header check of [`common::raster::icon`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    format: Format,
    bytes: Vec<u8>,
}

impl Icon {
    pub fn new(bytes: Vec<u8>) -> Result<Self, RasterError> {
        Ok(Icon {
            format: raster::icon(&bytes)?,
            bytes,
        })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The name it has in a package and under `plugins/<id>/`, whatever the manifest calls it.
    pub fn file_name(&self) -> &'static str {
        match self.format {
            Format::Png => PNG,
            Format::Webp => WEBP,
        }
    }

    pub fn mime(&self) -> &'static str {
        match self.format {
            Format::Png => "image/png",
            Format::Webp => "image/webp",
        }
    }

    /// The icon an installed plugin's directory holds.
    pub fn installed(dir: &Path) -> Result<Option<Self>, IconError> {
        let present: Vec<_> = FILE_NAMES
            .iter()
            .map(|name| dir.join(name))
            .filter(|path| path.symlink_metadata().is_ok())
            .collect();
        match present.as_slice() {
            [] => Ok(None),
            [path] => Icon::read(path).map(Some),
            _ => Err(IconError::Both),
        }
    }

    pub fn read(path: &Path) -> Result<Self, IconError> {
        Icon::checked(path, common::fsys::read_regular(path, raster::MAX_BYTES))
    }

    /// The file `plugin.toml` names, which no link on its path may leave `dir` to reach.
    pub fn project(dir: &Path, manifest: &Manifest) -> Result<Option<Icon>, IconError> {
        let Some(key) = &manifest.icon else {
            return Ok(None);
        };
        if !is_file_key(key, ICON_EXTENSIONS) {
            return Err(ManifestError::Icon(key.clone()).into());
        }
        let relative = Path::new(key);
        let icon = Icon::checked(
            &dir.join(relative),
            common::fsys::read_regular_beneath(dir, relative, raster::MAX_BYTES),
        )?;
        Icon::agree(manifest, Some(&icon))?;
        Ok(Some(icon))
    }

    /// Whether the manifest names an icon exactly when the package carries one, in that format's
    /// extension.
    pub fn agree(manifest: &Manifest, icon: Option<&Icon>) -> Result<(), IconError> {
        match (&manifest.icon, icon) {
            (None, None) => Ok(()),
            (Some(key), None) => Err(IconError::Missing(key.clone())),
            (None, Some(_)) => Err(IconError::Unnamed),
            (Some(key), Some(icon)) => {
                match key.ends_with(&format!(".{}", icon.format.extension())) {
                    true => Ok(()),
                    false => Err(IconError::Format(key.clone())),
                }
            }
        }
    }

    fn checked(path: &Path, read: std::io::Result<Option<Vec<u8>>>) -> Result<Self, IconError> {
        let file = path.display().to_string();
        match read {
            Ok(Some(bytes)) => Ok(Icon::new(bytes)?),
            Ok(None) => Err(IconError::NotAFile(file)),
            Err(error) => Err(IconError::Unreadable {
                file,
                detail: error.to_string(),
            }),
        }
    }
}
