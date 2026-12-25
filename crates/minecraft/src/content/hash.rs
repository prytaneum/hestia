use std::fmt::Write;
use std::fs::File;
use std::io::{self, Read};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::thread;

use futures_util::{StreamExt, TryStreamExt, stream};
use sha1::{Digest, Sha1};
use sha2::{Sha256, Sha512};

use super::ContentError;
use super::provider::Fingerprint;
use crate::core::fs;

const CHUNK: usize = 64 * 1024;
const KEY: HashKind = HashKind::Sha1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HashKind {
    Sha1,
    Sha256,
    Sha512,
    Fingerprint,
}

#[derive(Debug, Clone)]
pub(crate) struct HashedFile {
    pub path: PathBuf,
    pub key: String,
}

impl HashKind {
    pub(crate) async fn of(self, path: &Path) -> Result<String, ContentError> {
        let owned = path.to_path_buf();
        fs::blocking(move || match self {
            Self::Sha1 => digest::<Sha1>(&owned),
            Self::Sha256 => digest::<Sha256>(&owned),
            Self::Sha512 => digest::<Sha512>(&owned),
            Self::Fingerprint => fingerprint(&owned),
        })
        .await
        .map_err(ContentError::io(path))
    }
}

impl HashedFile {
    pub(crate) async fn read(path: PathBuf) -> Result<Self, ContentError> {
        let key = KEY.of(&path).await?;
        Ok(Self { path, key })
    }

    pub(crate) async fn hash(&self, kind: HashKind) -> Result<String, ContentError> {
        if kind == KEY {
            Ok(self.key.clone())
        } else {
            kind.of(&self.path).await
        }
    }
}

pub(super) fn concurrency() -> usize {
    thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

pub(super) async fn hashes(
    files: Vec<HashedFile>,
    kind: HashKind,
) -> Result<Vec<(String, HashedFile)>, ContentError> {
    stream::iter(files)
        .map(|file| async move { Ok((file.hash(kind).await?, file)) })
        .buffered(concurrency())
        .try_collect()
        .await
}

fn digest<D: Digest>(path: &Path) -> io::Result<String> {
    let mut hasher = D::new();
    chunks(path, |chunk| hasher.update(chunk))?;
    Ok(hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        }))
}

fn fingerprint(path: &Path) -> io::Result<String> {
    let mut counted = 0;
    chunks(path, |chunk| counted += Fingerprint::counted(chunk))?;
    let mut fingerprint = Fingerprint::new(counted);
    chunks(path, |chunk| fingerprint.update(chunk))?;
    Ok(fingerprint.finish().to_string())
}

fn chunks(path: &Path, mut each: impl FnMut(&[u8])) -> io::Result<()> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0; CHUNK];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(());
        }
        each(&buffer[..read]);
    }
}
