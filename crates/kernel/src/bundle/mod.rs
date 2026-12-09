mod catalogue;
mod module;

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use sha2::{Digest, Sha256};

pub use catalogue::{is_locale, Catalogue, CatalogueError};
pub use module::{ModuleError, Registered, Slotted, UiModule};

use crate::grant::is_plain_name;

pub const MODULE: &str = "ui/hestia.json";
pub const DEFAULT_ENTRY: &str = "ui/index.js";
pub const BUNDLE_MAX: u64 = 4 << 20;
pub const BUNDLE_MEMBERS_MAX: usize = 256;
const PATH_MAX: usize = 255;
const DIRS: [&str; 3] = ["ui", "assets", "messages"];
const MESSAGES: &str = "messages";

#[derive(Debug, thiserror::Error)]
pub enum BundleError {
    #[error("'{0}' is not a path a package may hold: plain names under ui/, assets/ or messages/")]
    Path(String),
    #[error("'{0}' cannot be served: each name under assets/ is letters, digits, `_`, `-` and `.`, and does not start with `.`")]
    Unservable(String),
    #[error("'{0}' is a second member of the same name, or differs from one only in case")]
    Duplicate(String),
    #[error("the bundle holds more than {BUNDLE_MEMBERS_MAX} members")]
    TooMany,
    #[error("the bundle is larger than {BUNDLE_MAX} bytes unpacked")]
    TooLarge,
    #[error("'{0}' is not a catalogue: messages/<BCP 47 tag>.json")]
    Messages(String),
    #[error("{0} is a link or not a regular file")]
    NotAFile(String),
    #[error("cannot read {file}: {detail}")]
    Unreadable { file: String, detail: String },
    #[error(transparent)]
    Catalogue(#[from] CatalogueError),
}

/// Every member is covered by the package signature and the approved digest.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Bundle {
    members: BTreeMap<String, Vec<u8>>,
    folded: HashSet<String>,
    size: u64,
}

fn plain_path(name: &str) -> bool {
    name.len() <= PATH_MAX
        && name
            .split('/')
            .all(|part| is_plain_name(part) && !part.chars().any(char::is_control))
}

fn valid_path(name: &str) -> bool {
    let Some((dir, rest)) = name.split_once('/') else {
        return false;
    };
    DIRS.contains(&dir)
        && plain_path(name)
        && (dir != MESSAGES || rest.strip_suffix(".json").is_some_and(is_locale))
}

pub fn is_page(name: &str) -> bool {
    name.starts_with("assets/") && name.to_ascii_lowercase().ends_with(".html")
}

pub fn is_script(name: &str) -> bool {
    name.ends_with(".js") && valid_path(name)
}

impl Bundle {
    /// The documents of `assets/` that a `Frame` can show.
    pub fn pages(&self) -> impl Iterator<Item = &str> {
        self.members
            .keys()
            .map(String::as_str)
            .filter(|name| is_page(name))
    }

    /// The first `assets/` member the `hestia-plugin` scheme could not serve under its own name.
    pub fn unservable(&self) -> Option<&str> {
        let served = |part: &str| {
            let mut bytes = part.bytes();
            bytes
                .next()
                .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        };
        self.members
            .keys()
            .map(String::as_str)
            .filter_map(|name| Some((name, name.strip_prefix("assets/")?)))
            .find(|(_, rest)| !rest.split('/').all(served))
            .map(|(name, _)| name)
    }

    pub fn is_member(name: &str) -> bool {
        name.split_once('/')
            .is_some_and(|(dir, _)| DIRS.contains(&dir))
    }

    pub fn insert(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), BundleError> {
        if !valid_path(name) {
            return Err(match name.starts_with("messages/") {
                true => BundleError::Messages(name.to_owned()),
                false => BundleError::Path(name.to_owned()),
            });
        }
        if self.members.len() >= BUNDLE_MEMBERS_MAX {
            return Err(BundleError::TooMany);
        }
        if self.size + bytes.len() as u64 > BUNDLE_MAX {
            return Err(BundleError::TooLarge);
        }
        if !self.folded.insert(name.to_uppercase()) {
            return Err(BundleError::Duplicate(name.to_owned()));
        }
        self.size += bytes.len() as u64;
        self.members.insert(name.to_owned(), bytes);
        Ok(())
    }

    pub fn remaining(&self) -> u64 {
        BUNDLE_MAX - self.size
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.members.get(name).map(Vec::as_slice)
    }

    pub fn members(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.members
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
    }

    /// SHA-256 over the sorted lines `<path> NUL <sha256 of the member>`, or `-` for no members.
    pub fn digest(&self) -> String {
        if self.members.is_empty() {
            return "-".to_owned();
        }
        let mut hash = Sha256::new();
        for (name, bytes) in &self.members {
            hash.update(name.as_bytes());
            hash.update([0]);
            hash.update(hex::encode(Sha256::digest(bytes)));
            hash.update(b"\n");
        }
        hex::encode(hash.finalize())
    }

    pub fn module(&self) -> Result<Option<UiModule>, ModuleError> {
        self.get(MODULE).map(UiModule::parse).transpose()
    }

    pub fn catalogue(&self, default_locale: &str) -> Result<Catalogue, BundleError> {
        Catalogue::read(self, default_locale).map_err(Into::into)
    }

    /// What `dir` holds under the three folders; none of it may be or lie behind a link.
    pub fn read_dir(dir: &Path) -> Result<Bundle, BundleError> {
        let mut bundle = Bundle::default();
        for top in DIRS {
            match dir.join(top).symlink_metadata() {
                Ok(_) => bundle.read_tree(dir, top)?,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(unreadable(top, error)),
            }
        }
        Ok(bundle)
    }

    fn read_tree(&mut self, root: &Path, name: &str) -> Result<(), BundleError> {
        if !plain_path(name) {
            return Err(BundleError::Path(name.to_owned()));
        }
        let path = root.join(name);
        let kind = path
            .symlink_metadata()
            .map_err(|error| unreadable(name, error))?
            .file_type();
        if kind.is_file() {
            let bytes = common::fsys::read_regular_beneath(root, Path::new(name), self.remaining())
                .map_err(|error| unreadable(name, error))?
                .ok_or_else(|| BundleError::NotAFile(name.to_owned()))?;
            return self.insert(name, bytes);
        }
        if !kind.is_dir() {
            return Err(BundleError::NotAFile(name.to_owned()));
        }
        let mut children = Vec::new();
        for entry in std::fs::read_dir(&path).map_err(|error| unreadable(name, error))? {
            if self.members.len() + children.len() >= BUNDLE_MEMBERS_MAX {
                return Err(BundleError::TooMany);
            }
            let entry = entry.map_err(|error| unreadable(name, error))?;
            children.push(
                entry
                    .file_name()
                    .into_string()
                    .map_err(|_| BundleError::Path(name.to_owned()))?,
            );
        }
        children.sort();
        children
            .iter()
            .try_for_each(|child| self.read_tree(root, &format!("{name}/{child}")))
    }
}

fn unreadable(file: &str, error: std::io::Error) -> BundleError {
    BundleError::Unreadable {
        file: file.to_owned(),
        detail: error.to_string(),
    }
}
