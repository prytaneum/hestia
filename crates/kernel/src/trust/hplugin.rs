//! Nothing of the archive is trusted until it is read under its caps and the signature
//! verifies.

use std::collections::HashSet;
use std::io::{Cursor, Read, Write};

use common::raster::MAX_BYTES as ICON_MAX;
use sha2::{Digest, Sha256};

use super::error::TrustError;
use super::signature::Signer;
use crate::icon::{Icon, FILE_NAMES};
use crate::manifest::{COMPONENT_MAX, MANIFEST_MAX};
use crate::readme::{Readme, FILE_NAME as README, MAX_BYTES as README_MAX};

const MANIFEST: &str = "plugin.toml";
const COMPONENT: &str = "plugin.wasm";
const SIGNATURE: &str = "plugin.minisig";
const SIGNATURE_MAX: u64 = 4 << 10;
const SYMLINK: u32 = 0o120000;
const FILE_TYPE: u32 = 0o170000;

pub(crate) const ARCHIVE_MAX: u64 = COMPONENT_MAX + (1 << 20);

pub struct Hplugin {
    pub manifest: Vec<u8>,
    pub wasm: Vec<u8>,
    pub icon: Option<Icon>,
    pub readme: Option<Readme>,
    signature: String,
}

fn refused(reason: impl Into<String>) -> TrustError {
    TrustError::Archive(reason.into())
}

fn optional_digest(bytes: Option<&[u8]>) -> String {
    bytes.map_or_else(
        || "-".to_owned(),
        |bytes| hex::encode(Sha256::digest(bytes)),
    )
}

/// The id and version are the manifest's, so a signature cannot be moved to another plugin or
/// release. A package without an icon or a readme signs `-` in its place.
pub fn statement(
    id: &str,
    version: &str,
    manifest: &[u8],
    wasm: &[u8],
    icon: Option<&[u8]>,
    readme: Option<&[u8]>,
) -> Vec<u8> {
    format!(
        "hestia-hplugin-v2\n{id}\n{version}\n{}\n{}\n{}\n{}\n",
        hex::encode(Sha256::digest(manifest)),
        hex::encode(Sha256::digest(wasm)),
        optional_digest(icon),
        optional_digest(readme),
    )
    .into_bytes()
}

fn read_entry(entry: impl Read, name: &str, max: u64) -> Result<Vec<u8>, TrustError> {
    let mut bytes = Vec::new();
    entry
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| refused(format!("{name} cannot be read: {error}")))?;
    match bytes.len() as u64 > max {
        true => Err(refused(format!("{name} is larger than {max} bytes"))),
        false => Ok(bytes),
    }
}

impl Hplugin {
    /// Exactly the entries [`Hplugin::read`] accepts: the three, and the icon and readme when
    /// there are.
    pub fn pack(
        manifest: &[u8],
        wasm: &[u8],
        icon: Option<&Icon>,
        readme: Option<&Readme>,
        signature: &str,
    ) -> Result<Vec<u8>, TrustError> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        let mut entries = vec![
            (MANIFEST, manifest),
            (COMPONENT, wasm),
            (SIGNATURE, signature.as_bytes()),
        ];
        entries.extend(icon.map(|icon| (icon.file_name(), icon.bytes())));
        entries.extend(readme.map(|readme| (README, readme.bytes())));
        for (name, bytes) in entries {
            zip.start_file(name, options)
                .map_err(|error| refused(format!("{name} cannot be written: {error}")))?;
            zip.write_all(bytes)
                .map_err(|error| refused(format!("{name} cannot be written: {error}")))?;
        }
        let archive = zip
            .finish()
            .map_err(|error| refused(format!("the archive cannot be finished: {error}")))?;
        Ok(archive.into_inner())
    }

    pub fn read(archive: &[u8]) -> Result<Hplugin, TrustError> {
        if archive.len() as u64 > ARCHIVE_MAX {
            return Err(refused("it is larger than a package may be"));
        }
        let mut zip = zip::ZipArchive::new(Cursor::new(archive))
            .map_err(|error| refused(format!("it is not a zip: {error}")))?;
        if !(3..=5).contains(&zip.len()) {
            return Err(refused(format!(
                "it holds {} entries, not 3 to 5",
                zip.len()
            )));
        }
        let (mut manifest, mut wasm, mut signature, mut icon) = (None, None, None, None);
        let mut readme = None;
        let mut seen = HashSet::new();
        for index in 0..zip.len() {
            let entry = zip
                .by_index(index)
                .map_err(|error| refused(format!("an entry cannot be read: {error}")))?;
            let name = entry
                .name()
                .map_err(|error| refused(format!("an entry has no readable name: {error}")))?
                .into_owned();
            if entry.is_dir() || entry.unix_mode().is_some_and(|m| m & FILE_TYPE == SYMLINK) {
                return Err(refused(format!("{name} is not a regular file")));
            }
            if !seen.insert(name.clone()) {
                return Err(refused(format!("{name} appears twice")));
            }
            match name.as_str() {
                MANIFEST => manifest = Some(read_entry(entry, &name, MANIFEST_MAX)?),
                COMPONENT => wasm = Some(read_entry(entry, &name, COMPONENT_MAX)?),
                SIGNATURE => signature = Some(read_entry(entry, &name, SIGNATURE_MAX)?),
                README => {
                    let bytes = read_entry(entry, &name, README_MAX)?;
                    readme = Some(
                        Readme::new(bytes)
                            .map_err(|error| refused(format!("{name} is refused: {error}")))?,
                    );
                }
                _ if FILE_NAMES.contains(&name.as_str()) => {
                    if icon.is_some() {
                        return Err(refused("it holds a second icon"));
                    }
                    let bytes = read_entry(entry, &name, ICON_MAX)?;
                    let found = Icon::new(bytes)
                        .map_err(|error| refused(format!("{name} is refused: {error}")))?;
                    if found.file_name() != name {
                        return Err(refused(format!("{name} is not the format it says")));
                    }
                    icon = Some(found);
                }
                _ => return Err(refused(format!("{name} is not part of a package"))),
            }
        }
        match (manifest, wasm, signature) {
            (Some(manifest), Some(wasm), Some(signature)) => Ok(Hplugin {
                manifest,
                wasm,
                icon,
                readme,
                signature: String::from_utf8(signature)
                    .map_err(|_| refused("plugin.minisig is not text"))?,
            }),
            _ => Err(refused(
                "it lacks plugin.toml, plugin.wasm or plugin.minisig",
            )),
        }
    }

    pub fn verify(&self, author: &Signer, id: &str, version: &str) -> Result<(), TrustError> {
        let statement = statement(
            id,
            version,
            &self.manifest,
            &self.wasm,
            self.icon.as_ref().map(Icon::bytes),
            self.readme.as_ref().map(Readme::bytes),
        );
        author
            .verify(&statement, &self.signature)
            .map(|_| ())
            .map_err(|_| TrustError::PackageSignature)
    }
}
