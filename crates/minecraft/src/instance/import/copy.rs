use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

use zip::ZipArchive;

use crate::core::fs;
use crate::instance::progress::Counter;
use crate::instance::walk::walk;

pub(super) fn copy(source: &Path, target: &Path, counter: &Counter) -> io::Result<()> {
    let walked = walk(source)?;
    counter.set_total(walked.total);
    for (relative, _) in &walked.files {
        let destination = target.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        counter.add(std::fs::copy(source.join(relative), destination)?);
    }
    Ok(())
}

pub(super) fn unpack(
    path: &Path,
    prefix: &Path,
    target: &Path,
    counter: &Counter,
) -> io::Result<()> {
    let mut zip = ZipArchive::new(BufReader::new(File::open(path)?))?;
    let mut total = 0;
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index)?;
        if entry
            .enclosed_name()
            .is_some_and(|name| name.starts_with(prefix))
        {
            total += entry.size();
        }
    }
    counter.set_total(total);
    fs::unzip(
        &mut zip,
        prefix,
        target,
        |path| path,
        |bytes| counter.add(bytes),
    )
}
