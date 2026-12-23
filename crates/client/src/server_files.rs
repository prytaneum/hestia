use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use api::servers::{FoundServer, InspectServer, ListSoftware, ServerSample, Software};
use common::fs::{slashed, walk};
use zip::ZipArchive;

use crate::{Client, ClientError};

const MAX_EVIDENCE: u64 = 512 * 1024;
const SAMPLED_DEPTH: usize = 2;

#[derive(Debug, Clone)]
pub struct ServerFiles {
    pub path: PathBuf,
    pub root: String,
    pub name: String,
    pub size: u64,
}

impl Client {
    pub async fn inspect(&self, path: &Path) -> Result<(ServerFiles, FoundServer), ClientError> {
        let software = self.send(&ListSoftware {}, &()).await?;
        let mut roots: Vec<String> = software.iter().map(|it| it.root_file.clone()).collect();
        roots.sort();
        roots.dedup();
        let source = path.to_path_buf();
        let missing = roots.join(", ");
        let found = tokio::task::spawn_blocking(move || {
            if source.is_dir() {
                folder(&source, &roots, &software)
            } else {
                archive(&source, &roots, &software)
            }
        })
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(ClientError::io(path.display()))?;
        let (files, sample) = found.ok_or_else(|| ClientError::NoServer {
            name: common::fs::canonical(path)
                .unwrap_or_else(|_| path.to_path_buf())
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
            missing,
        })?;
        let found = self.send(&InspectServer {}, &sample).await?;
        Ok((files, found))
    }
}

fn folder(
    path: &Path,
    roots: &[String],
    software: &[Software],
) -> io::Result<Option<(ServerFiles, ServerSample)>> {
    let is_root = |dir: &Path| roots.iter().any(|root| dir.join(root).is_file());
    let mut root = common::fs::canonical(path)?;
    if !is_root(&root) {
        let mut inside = std::fs::read_dir(&root)?
            .flatten()
            .map(|entry| entry.path())
            .filter(|dir| is_root(dir));
        root = match (inside.next(), inside.next()) {
            (Some(only), None) => only,
            _ => return Ok(None),
        };
    }
    let walked = walk(&root, |_, _| true)?;
    let mut contents = BTreeMap::new();
    for file in evidence(software) {
        if let Ok(opened) = File::open(root.join(file)) {
            contents.insert(file.clone(), head(opened)?);
        }
    }
    let files = ServerFiles {
        name: name(&root),
        path: root,
        root: String::new(),
        size: walked.total,
    };
    let sample = ServerSample {
        files: sampled(walked.files.iter().map(|(file, _)| file.as_path())),
        contents,
    };
    Ok(Some((files, sample)))
}

fn archive(
    path: &Path,
    roots: &[String],
    software: &[Software],
) -> io::Result<Option<(ServerFiles, ServerSample)>> {
    let Ok(mut zip) = ZipArchive::new(BufReader::new(File::open(path)?)) else {
        return Ok(None);
    };
    let mut files: BTreeMap<PathBuf, (usize, u64)> = BTreeMap::new();
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index)?;
        if let Some(name) = entry.enclosed_name().filter(|_| entry.is_file()) {
            files.insert(name, (index, entry.size()));
        }
    }
    let depth = |dir: &Path| dir.components().count();
    let found: BTreeSet<&Path> = files
        .keys()
        .filter(|file| roots.iter().any(|root| file.ends_with(root)))
        .filter_map(|file| file.parent())
        .collect();
    let shallowest = found.iter().map(|dir| depth(dir)).min();
    let mut shallow = found.iter().filter(|dir| Some(depth(dir)) == shallowest);
    let root = match (shallow.next(), shallow.next()) {
        (Some(only), None) => only.to_path_buf(),
        _ => return Ok(None),
    };
    files.retain(|file, _| file.starts_with(&root));
    let mut contents = BTreeMap::new();
    for file in evidence(software) {
        if let Some((index, _)) = files.get(&root.join(file)) {
            contents.insert(file.clone(), head(zip.by_index(*index)?)?);
        }
    }
    let sample = ServerSample {
        files: sampled(
            files
                .keys()
                .filter_map(|file| file.strip_prefix(&root).ok()),
        ),
        contents,
    };
    let files = ServerFiles {
        path: path.to_path_buf(),
        name: root.file_name().map_or_else(
            || name(path),
            |folder| folder.to_string_lossy().into_owned(),
        ),
        root: slashed(&root),
        size: files.values().map(|(_, size)| size).sum(),
    };
    Ok(Some((files, sample)))
}

fn evidence(software: &[Software]) -> BTreeSet<&String> {
    software.iter().flat_map(|it| &it.evidence).collect()
}

fn sampled<'a>(files: impl Iterator<Item = &'a Path>) -> Vec<String> {
    files
        .filter(|file| file.components().count() <= SAMPLED_DEPTH)
        .map(slashed)
        .collect()
}

fn head(file: impl Read) -> io::Result<String> {
    let mut bytes = Vec::new();
    file.take(MAX_EVIDENCE).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn name(path: &Path) -> String {
    let name = if path.is_dir() {
        path.file_name()
    } else {
        path.file_stem()
    };
    name.unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
