use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

const RENAME_ATTEMPTS: u32 = 5;
const RENAME_BACKOFF: Duration = Duration::from_millis(200);

static NEXT_STAGED: AtomicU64 = AtomicU64::new(0);

pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match fs::rename(from, to) {
            Err(error)
                if attempt < RENAME_ATTEMPTS && error.kind() == ErrorKind::PermissionDenied =>
            {
                thread::sleep(RENAME_BACKOFF * attempt);
                attempt += 1;
            }
            result => return result,
        }
    }
}

pub struct Walked {
    pub files: Vec<(PathBuf, u64)>,
    pub total: u64,
}

pub fn walk(root: &Path, keep: impl Fn(&Path, bool) -> bool) -> io::Result<Walked> {
    let mut files = Vec::new();
    visit(root, Path::new(""), &keep, &mut Vec::new(), &mut files)?;
    let total = files.iter().map(|(_, size)| size).sum();
    Ok(Walked { files, total })
}

fn visit(
    root: &Path,
    relative: &Path,
    keep: &impl Fn(&Path, bool) -> bool,
    parents: &mut Vec<PathBuf>,
    files: &mut Vec<(PathBuf, u64)>,
) -> io::Result<()> {
    let dir = root.join(relative);
    let failed =
        |error: io::Error| io::Error::new(error.kind(), format!("{}: {error}", dir.display()));
    let (real, entries) = match canonical(&dir).and_then(|real| Ok((real, fs::read_dir(&dir)?))) {
        Err(error) if error.kind() == ErrorKind::NotFound && !parents.is_empty() => return Ok(()),
        opened => opened.map_err(failed)?,
    };
    if parents.contains(&real) {
        return Ok(());
    }
    parents.push(real);
    for entry in entries {
        let entry = entry.map_err(failed)?;
        let path = relative.join(entry.file_name());
        let Ok(metadata) = fs::metadata(entry.path()) else {
            continue;
        };
        if !keep(&path, metadata.is_dir()) {
            continue;
        }
        if metadata.is_dir() {
            visit(root, &path, keep, parents, files)?;
        } else if metadata.is_file() {
            files.push((path, metadata.len()));
        }
    }
    parents.pop();
    Ok(())
}

pub fn slashed(path: &Path) -> String {
    let parts: Vec<_> = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    parts.join("/")
}

pub fn canonical(path: &Path) -> io::Result<PathBuf> {
    dunce::canonicalize(path)
}

pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    write_staged(path, contents, OpenOptions::new())
}

pub fn write_private(path: &Path, contents: &[u8]) -> io::Result<()> {
    let options = OpenOptions::new();
    #[cfg(unix)]
    let options = {
        let mut options = options;
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options
    };
    write_staged(path, contents, options)
}

fn write_staged(path: &Path, contents: &[u8], mut options: OpenOptions) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut staged = path.as_os_str().to_owned();
    staged.push(format!(
        ".{}-{}.tmp",
        std::process::id(),
        NEXT_STAGED.fetch_add(1, Ordering::Relaxed)
    ));
    let staged = PathBuf::from(staged);
    let result = options
        .write(true)
        .create(true)
        .truncate(true)
        .open(&staged)
        .and_then(|mut file| {
            file.write_all(contents)?;
            file.sync_all()
        })
        .and_then(|()| rename(&staged, path));
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}
