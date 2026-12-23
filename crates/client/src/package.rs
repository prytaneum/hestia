use std::error::Error;
use std::fs::{File, Metadata};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use common::fs::{Walked, slashed, walk};
use futures_util::stream::poll_fn;
use hyper::body::Bytes;
use tokio::io::AsyncRead;
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio_util::io::StreamReader;
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::ClientError;

const CHUNK: usize = 256 * 1024;
const PENDING: usize = 8;

pub struct Package {
    pub reader: Pin<Box<dyn AsyncRead + Send>>,
    pub size: u64,
}

#[derive(Debug, thiserror::Error)]
#[error("{}: {source}", path.display())]
pub(crate) struct Unreadable {
    path: PathBuf,
    source: io::Error,
}

impl Unreadable {
    pub(crate) fn find(error: &(dyn Error + 'static)) -> Option<ClientError> {
        let mut current = Some(error);
        while let Some(error) = current {
            let inner = error
                .downcast_ref::<io::Error>()
                .and_then(io::Error::get_ref);
            if let Some(Self { path, source }) = inner.and_then(|inner| inner.downcast_ref()) {
                let source = io::Error::new(source.kind(), source.to_string());
                return Some(ClientError::io(path.display())(source));
            }
            current = error.source();
        }
        None
    }
}

impl Package {
    pub async fn open(path: &Path) -> Result<Self, ClientError> {
        let failed = |error| ClientError::io(path.display())(error);
        let metadata = tokio::fs::metadata(path).await.map_err(failed)?;
        if metadata.is_dir() {
            Self::folder(path).await.map_err(failed)
        } else {
            let file = tokio::fs::File::open(path).await.map_err(failed)?;
            Ok(Self {
                reader: Box::pin(file),
                size: metadata.len(),
            })
        }
    }

    async fn folder(path: &Path) -> io::Result<Self> {
        let root = path.to_path_buf();
        let walked = tokio::task::spawn_blocking(move || walk(&root, |_, _| true))
            .await
            .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))?;
        let size = walked.total;
        let (sender, mut chunks): (_, Receiver<io::Result<Bytes>>) = channel(PENDING);
        let root = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            if let Err(error) = pack(&root, &walked, &sender) {
                let _ = sender.blocking_send(Err(error));
            }
        });
        Ok(Self {
            reader: Box::pin(StreamReader::new(poll_fn(move |context| {
                chunks.poll_recv(context)
            }))),
            size,
        })
    }
}

struct Chunks(Sender<io::Result<Bytes>>);

impl Write for Chunks {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = self.0.blocking_send(Ok(Bytes::copy_from_slice(bytes)));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn pack(root: &Path, walked: &Walked, into: &Sender<io::Result<Bytes>>) -> io::Result<()> {
    let chunks = BufWriter::with_capacity(CHUNK, Chunks(into.clone()));
    let mut zip = ZipWriter::new_stream(chunks);
    for (relative, _) in &walked.files {
        if into.is_closed() {
            return Ok(());
        }
        let path = root.join(relative);
        let unreadable = |source| {
            io::Error::other(Unreadable {
                path: path.clone(),
                source,
            })
        };
        let mut file = File::open(&path).map_err(unreadable)?;
        let metadata = file.metadata().map_err(unreadable)?;
        zip.start_file(slashed(relative), options(&metadata))?;
        io::copy(&mut file, &mut zip).map_err(unreadable)?;
    }
    zip.finish()?.into_inner().flush()
}

fn options(metadata: &Metadata) -> SimpleFileOptions {
    let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let modified = DateTime::<Utc>::from(modified).naive_utc();
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .large_file(true)
        .last_modified_time(zip::DateTime::try_from(modified).unwrap_or_default())
}
