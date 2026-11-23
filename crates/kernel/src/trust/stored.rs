use std::io;
use std::path::{Path, PathBuf};

use common::{atomic, fsys};

use super::error::TrustError;
use super::fetch::{INDEX_MAX, SIGNATURE_MAX};
use super::index::Index;
use super::repositories::Repository;
use super::signature::Signer;

const BODY: &str = "index.json";
const SIGNATURE: &str = "index.json.minisig";

#[derive(Clone)]
pub struct Indexes {
    root: PathBuf,
}

impl Indexes {
    pub fn new(data_home: &Path) -> Self {
        Indexes {
            root: data_home.join("meta").join("indexes"),
        }
    }

    // An id comes from a client: only a valid one may name a directory under the root.
    fn dir(&self, repository: &str) -> Option<PathBuf> {
        crate::id::is_valid(repository).then(|| self.root.join(repository))
    }

    pub fn put(&self, repository: &str, body: &[u8], signature: &str) -> io::Result<()> {
        let dir = self.dir(repository).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "not a valid repository id")
        })?;
        std::fs::create_dir_all(&dir)?;
        atomic::write(&dir.join(BODY), body)?;
        atomic::write(&dir.join(SIGNATURE), signature.as_bytes())
    }

    pub fn remove(&self, repository: &str) -> io::Result<()> {
        let Some(dir) = self.dir(repository) else {
            return Ok(());
        };
        match fsys::remove_dir_all(dir) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    pub fn load(
        &self,
        repository: &Repository,
        signer: &Signer,
    ) -> Result<Option<Index>, TrustError> {
        let Some(dir) = self.dir(&repository.id) else {
            return Ok(None);
        };
        let unreadable = |error: io::Error| TrustError::Stored(error.to_string());
        let body = fsys::read_regular(&dir.join(BODY), INDEX_MAX).map_err(unreadable)?;
        let signature =
            fsys::read_regular(&dir.join(SIGNATURE), SIGNATURE_MAX).map_err(unreadable)?;
        let (Some(body), Some(signature)) = (body, signature) else {
            return Ok(None);
        };
        let verified = String::from_utf8(signature)
            .map_err(|_| TrustError::BadSignature)
            .and_then(|signature| {
                Index::verify_stored(
                    &body,
                    &signature,
                    signer,
                    &repository.id,
                    repository.sequence,
                )
            });
        match verified {
            Ok(index) => Ok(Some(index)),
            Err(error) => {
                if let Err(error) = self.remove(&repository.id) {
                    tracing::error!(repository = repository.id, %error, "stored index not deleted");
                }
                Err(error)
            }
        }
    }
}
