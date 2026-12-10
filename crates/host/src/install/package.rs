use std::path::Path;

use kernel::manifest::{COMPONENT_MAX, MANIFEST_MAX};
use kernel::package::Catalogue;
use kernel::{assemble, Assembled, Bundle, Icon, Manifest, Readme, Shape};

use super::{COMPONENT, MANIFEST};
use crate::error::PackageError;

pub(crate) struct Package {
    pub manifest: Manifest,
    pub manifest_bytes: Vec<u8>,
    pub wasm: Option<Vec<u8>>,
    pub icon: Option<Icon>,
    pub readme: Option<Readme>,
    pub bundle: Bundle,
    pub ui_entry: Option<String>,
    pub catalogue: Catalogue,
    pub shape: Shape,
}

fn parse(manifest_bytes: &[u8]) -> Result<Manifest, PackageError> {
    let text = std::str::from_utf8(manifest_bytes).map_err(|_| PackageError::NotUtf8)?;
    Ok(Manifest::parse(text)?)
}

impl Package {
    pub fn read(dir: &Path) -> Result<Self, PackageError> {
        let manifest_bytes = read_bounded(&dir.join(MANIFEST), MANIFEST_MAX)?;
        let manifest = parse(&manifest_bytes)?;
        let icon = Icon::project(dir, &manifest)?;
        let readme = Readme::project(dir, &manifest)?;
        Package::new(
            manifest_bytes,
            read_component(dir)?,
            icon,
            readme,
            Bundle::read_dir(dir)?,
        )
    }

    pub fn installed(dir: &Path) -> Result<Self, PackageError> {
        Package::new(
            read_bounded(&dir.join(MANIFEST), MANIFEST_MAX)?,
            read_component(dir)?,
            Icon::installed(dir)?,
            Readme::installed(dir)?,
            Bundle::read_dir(dir)?,
        )
    }

    pub fn new(
        manifest_bytes: Vec<u8>,
        wasm: Option<Vec<u8>>,
        icon: Option<Icon>,
        readme: Option<Readme>,
        bundle: Bundle,
    ) -> Result<Self, PackageError> {
        let manifest = parse(&manifest_bytes)?;
        Icon::agree(&manifest, icon.as_ref())?;
        Readme::agree(&manifest, readme.as_ref())?;
        let component = wasm.as_deref().map(Shape::read).transpose()?;
        let Assembled {
            shape,
            ui_entry,
            catalogue,
        } = assemble(&manifest, component, &bundle)?;
        Ok(Package {
            manifest,
            manifest_bytes,
            wasm,
            icon,
            readme,
            bundle,
            ui_entry,
            catalogue,
            shape,
        })
    }
}

fn read_component(dir: &Path) -> Result<Option<Vec<u8>>, PackageError> {
    match dir.join(COMPONENT).symlink_metadata() {
        Ok(_) => read_bounded(&dir.join(COMPONENT), COMPONENT_MAX).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PackageError::Unreadable {
            file: dir.join(COMPONENT).display().to_string(),
            detail: error.to_string(),
        }),
    }
}

fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, PackageError> {
    let file = path.display().to_string();
    let unreadable = |error: std::io::Error| PackageError::Unreadable {
        file: file.clone(),
        detail: error.to_string(),
    };
    let Some(bytes) = common::fs::read_regular(path, max).map_err(unreadable)? else {
        return Err(PackageError::NotAFile(file));
    };
    if bytes.len() as u64 > max {
        return Err(PackageError::TooLarge { file, max });
    }
    Ok(bytes)
}
