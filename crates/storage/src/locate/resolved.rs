use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::{Bootstrap, Roots, Source};
use crate::StorageError;

pub const HOME_ENV: &str = "HESTIA_HOME";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub home: PathBuf,
    pub source: Source,
}

pub fn resolve(
    env_home: Option<&OsStr>,
    bootstrap: &Bootstrap,
    roots: &Roots,
) -> Result<Resolved, StorageError> {
    let (home, source) = match (env_home.filter(|value| !value.is_empty()), &bootstrap.home) {
        (Some(env), _) => (PathBuf::from(env), Source::Env),
        (None, Some(pointer)) => (pointer.clone(), Source::Pointer),
        (None, None) => (roots.default_home().to_owned(), Source::Default),
    };
    require_absolute(&home)?;
    Ok(Resolved { home, source })
}

pub fn current(roots: &Roots) -> Result<Resolved, StorageError> {
    let bootstrap = Bootstrap::read(&roots.bootstrap())?;
    resolve(std::env::var_os(HOME_ENV).as_deref(), &bootstrap, roots)
}

pub(crate) fn require_absolute(path: &Path) -> Result<(), StorageError> {
    if path.is_absolute() {
        Ok(())
    } else {
        Err(StorageError::NotAbsolute(path.to_owned()))
    }
}
