use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Component, Path, PathBuf};

use zip::ZipArchive;

use super::apply::{MODS, PackArchive};
use super::manifest::PackManifest;
use crate::core::fs;

const CONFIG: &str = "config";
const MOD_FILE: &str = "jar";

#[derive(Debug, Clone)]
pub(super) struct Layer {
    archive: PathBuf,
    prefix: PathBuf,
}

pub(super) struct Layers {
    pub all: Vec<Layer>,
    pub complete: bool,
    pub left_out: usize,
}

impl Layers {
    pub(super) fn of(archive: &PackArchive, manifest: &PackManifest) -> io::Result<Self> {
        let mut all: Vec<Layer> = manifest
            .overrides
            .iter()
            .map(|prefix| Layer {
                archive: archive.path().to_path_buf(),
                prefix: PathBuf::from(prefix),
            })
            .collect();
        let Some(server) = archive.server() else {
            return Ok(Self {
                all,
                complete: false,
                left_out: 0,
            });
        };
        let layer = Layer {
            archive: server.to_path_buf(),
            prefix: wrapper(&names(server)?),
        };
        let mut wanted = manifest.files.len();
        for bundled in &all {
            wanted += bundled.mods()?;
        }
        let bundled = layer.mods()?;
        let complete = bundled * 2 >= wanted;
        let left_out = if complete {
            all.clear();
            wanted.saturating_sub(bundled)
        } else {
            0
        };
        all.push(layer);
        Ok(Self {
            all,
            complete,
            left_out,
        })
    }
}

impl Layer {
    pub(super) fn paths(&self) -> io::Result<Vec<PathBuf>> {
        Ok(names(&self.archive)?
            .iter()
            .filter_map(|name| name.strip_prefix(&self.prefix).ok())
            .filter_map(fs::contained)
            .collect())
    }

    fn mods(&self) -> io::Result<usize> {
        Ok(self
            .paths()?
            .iter()
            .filter(|path| path.starts_with(MODS))
            .filter(|path| path.extension().is_some_and(|kind| kind == MOD_FILE))
            .count())
    }

    pub(super) fn unpack(
        &self,
        root: &Path,
        place: impl Fn(PathBuf) -> Option<PathBuf>,
    ) -> io::Result<()> {
        let mut zip = open(&self.archive)?;
        fs::unzip(&mut zip, &self.prefix, root, place, |_| Ok(()))
    }
}

fn open(archive: &Path) -> io::Result<ZipArchive<BufReader<File>>> {
    Ok(ZipArchive::new(BufReader::new(File::open(archive)?))?)
}

fn names(archive: &Path) -> io::Result<Vec<PathBuf>> {
    Ok(open(archive)?
        .file_names()
        .flatten()
        .filter(|name| !name.ends_with('/'))
        .map(|name| PathBuf::from(name.as_ref()))
        .collect())
}

fn wrapper(names: &[PathBuf]) -> PathBuf {
    names
        .iter()
        .filter_map(|name| {
            let parts: Vec<Component> = name.components().collect();
            let at = parts
                .iter()
                .position(|part| [MODS, CONFIG].iter().any(|dir| part.as_os_str() == *dir))?;
            Some(parts[..at].iter().collect::<PathBuf>())
        })
        .min_by_key(|prefix| prefix.components().count())
        .unwrap_or_default()
}
