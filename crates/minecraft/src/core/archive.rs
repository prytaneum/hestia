use std::fs::{File, Metadata, ReadDir};
use std::io::{self, BufReader, BufWriter, ErrorKind, Read, Seek, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use zip::write::{SimpleFileOptions, ZipWriter};
use zip::{CompressionMethod, ZipArchive};

const CHUNK: usize = 64 * 1024;
const FASTEST: i64 = 1;
const SHARING_VIOLATION: i32 = 32;
const LOCK_VIOLATION: i32 = 33;
const SESSION_LOCK: &str = "session.lock";
const LISTED: usize = 5;

pub(crate) struct Archived {
    pub file: File,
    pub skipped: Vec<String>,
}

type OnBytes<'a> = dyn FnMut(&Path, u64) -> io::Result<()> + 'a;

struct Archiver<'a> {
    base: &'a Path,
    writer: ZipWriter<BufWriter<File>>,
    on_bytes: &'a mut OnBytes<'a>,
    held: Vec<PathBuf>,
    skipped: Vec<String>,
}

pub(crate) fn archive<'a>(
    base: &'a Path,
    dirs: &[PathBuf],
    into: File,
    on_bytes: &'a mut OnBytes<'a>,
) -> io::Result<Archived> {
    let mut archiver = Archiver {
        base,
        writer: ZipWriter::new(BufWriter::new(into)),
        on_bytes,
        held: Vec::new(),
        skipped: Vec::new(),
    };
    let mut pending = Vec::new();
    for dir in dirs {
        archiver.directory(dir, std::fs::read_dir(dir)?, &mut pending)?;
    }
    while let Some(dir) = pending.pop() {
        match std::fs::read_dir(&dir) {
            Err(error) if is_gone(&error) => {}
            Err(error) if is_held(&error) => archiver.skip(&dir, &error),
            entries => archiver.directory(&dir, entries?, &mut pending)?,
        }
    }
    for path in std::mem::take(&mut archiver.held) {
        if let Err(error) = archiver.file(&path)?
            && !is_gone(&error)
        {
            archiver.skip(&path, &error);
        }
    }
    let mut file = archiver
        .writer
        .finish()?
        .into_inner()
        .map_err(io::IntoInnerError::into_error)?;
    let end = file.stream_position()?;
    file.set_len(end)?;
    Ok(Archived {
        file,
        skipped: archiver.skipped,
    })
}

impl Archiver<'_> {
    fn directory(
        &mut self,
        dir: &Path,
        entries: ReadDir,
        pending: &mut Vec<PathBuf>,
    ) -> io::Result<()> {
        if let Some(name) = self.name(dir).filter(|name| !name.is_empty()) {
            self.writer
                .add_directory(name, SimpleFileOptions::default())?;
        }
        for entry in entries {
            let entry = entry?;
            if entry.file_name() == SESSION_LOCK {
                continue;
            }
            let (path, kind) = (entry.path(), entry.file_type()?);
            if self.name(&path).is_none() {
                self.skip(&path, &"its name is not valid Unicode");
            } else if kind.is_dir() {
                pending.push(path);
            } else if !kind.is_file() {
                self.skip(&path, &"it is not a regular file");
            } else if let Err(error) = self.file(&path)?
                && !is_gone(&error)
            {
                self.held.push(path);
            }
        }
        Ok(())
    }

    fn file(&mut self, path: &Path) -> io::Result<io::Result<()>> {
        let opened = File::open(path).and_then(|file| Ok((file.metadata()?, file)));
        let (metadata, source) = match opened {
            Err(error) if is_gone(&error) || is_held(&error) => return Ok(Err(error)),
            opened => opened.map_err(|error| unreadable(path, &error))?,
        };
        let mut source = source.take(metadata.len());
        let name = self.name(path).unwrap_or_default();
        self.writer.start_file(name, options(&metadata))?;
        let relative = path.strip_prefix(self.base).unwrap_or(path);
        let mut chunk = vec![0; CHUNK];
        loop {
            let read = match source.read(&mut chunk) {
                Ok(0) => return Ok(Ok(())),
                Ok(read) => read,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) if is_held(&error) => {
                    self.writer.abort_file()?;
                    return Ok(Err(error));
                }
                Err(error) => return Err(unreadable(path, &error)),
            };
            self.writer.write_all(&chunk[..read])?;
            (self.on_bytes)(relative, read as u64)?;
        }
    }

    fn skip(&mut self, path: &Path, reason: &dyn std::fmt::Display) {
        tracing::warn!(path = %path.display(), %reason, "left out of the archive");
        let relative = path.strip_prefix(self.base).unwrap_or(path);
        self.skipped.push(
            self.name(path)
                .unwrap_or_else(|| relative.to_string_lossy().into_owned()),
        );
    }

    fn name(&self, path: &Path) -> Option<String> {
        let parts: Option<Vec<&str>> = path
            .strip_prefix(self.base)
            .ok()?
            .components()
            .map(|part| part.as_os_str().to_str())
            .collect();
        parts.map(|parts| parts.join("/"))
    }
}

pub(crate) fn listed(skipped: &[String]) -> String {
    let shown = skipped[..skipped.len().min(LISTED)].join(", ");
    match skipped.len().saturating_sub(LISTED) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

pub(crate) fn extract(archive: &Path, into: &Path) -> io::Result<()> {
    open(archive)?.extract(into).map_err(io::Error::from)
}

pub(crate) fn unpacked_size(archive: &Path) -> io::Result<u64> {
    let size = open(archive)?.decompressed_size().unwrap_or_default();
    Ok(u64::try_from(size).unwrap_or(u64::MAX))
}

pub(super) fn open(archive: &Path) -> io::Result<ZipArchive<BufReader<File>>> {
    Ok(ZipArchive::new(BufReader::new(File::open(archive)?))?)
}

fn options(metadata: &Metadata) -> SimpleFileOptions {
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(FASTEST))
        .large_file(true);
    let options = match metadata.modified().map(DateTime::<Utc>::from) {
        Ok(modified) => options
            .last_modified_time(zip::DateTime::try_from(modified.naive_utc()).unwrap_or_default()),
        Err(_) => options,
    };
    #[cfg(unix)]
    let options = options.unix_permissions(std::os::unix::fs::PermissionsExt::mode(
        &metadata.permissions(),
    ));
    options
}

pub(super) fn unreadable(path: &Path, error: &io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

pub(super) fn is_gone(error: &io::Error) -> bool {
    error.kind() == ErrorKind::NotFound
}

pub(super) fn is_held(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::PermissionDenied | ErrorKind::ResourceBusy | ErrorKind::WouldBlock
    ) || (cfg!(windows)
        && matches!(
            error.raw_os_error(),
            Some(SHARING_VIOLATION | LOCK_VIOLATION)
        ))
}
