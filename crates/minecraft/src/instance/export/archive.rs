use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::instance::progress::Counter;

const PART: &str = ".part";

#[derive(Default)]
pub(crate) struct Archive {
    pub entries: Vec<(String, Vec<u8>)>,
    pub files: Vec<(PathBuf, String, u64)>,
    pub links_failed: bool,
}

impl Archive {
    pub(crate) fn entry(&mut self, name: &str, bytes: Vec<u8>) {
        self.entries.push((name.to_owned(), bytes));
    }

    pub(crate) fn file(&mut self, root: &Path, relative: &Path, size: u64, prefix: &str) {
        let name = relative.to_string_lossy().replace('\\', "/");
        self.files
            .push((root.join(relative), format!("{prefix}/{name}"), size));
    }

    pub(crate) fn total(&self) -> u64 {
        self.files.iter().map(|(_, _, size)| size).sum()
    }
}

pub(crate) fn part(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_owned();
    name.push(PART);
    PathBuf::from(name)
}

pub(crate) fn write(archive: &Archive, dest: &Path, counter: &Counter) -> io::Result<()> {
    let part = part(dest);
    match zip(archive, &part, counter) {
        Ok(()) => common::fs::rename(&part, dest),
        Err(error) => {
            let _ = std::fs::remove_file(&part);
            Err(error)
        }
    }
}

fn zip(archive: &Archive, part: &Path, counter: &Counter) -> io::Result<()> {
    let mut writer = ZipWriter::new(BufWriter::new(File::create(part)?));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    for (name, bytes) in &archive.entries {
        writer.start_file(name.as_str(), options)?;
        writer.write_all(bytes)?;
    }
    for (source, name, _) in &archive.files {
        writer.start_file(name.as_str(), options)?;
        counter.add(io::copy(&mut File::open(source)?, &mut writer)?);
    }
    writer
        .finish()?
        .into_inner()
        .map_err(io::IntoInnerError::into_error)?
        .sync_all()
}
