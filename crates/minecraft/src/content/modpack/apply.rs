use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use common::download::{Checksum, Job, Progress};
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use super::manifest::{PackEntry, PackManifest, read};
use crate::content::files::DISABLED;
use crate::content::install::{blocked, job};
use crate::content::provider::{Project, Target, Version};
use crate::content::{Content, ContentError, ContentKind, InstallRequest};
use crate::core::fs;

const RESOURCE_PACKS: &str = "resourcepacks";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Blocked {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct Applied {
    pub files: Vec<String>,
    pub blocked: Vec<Blocked>,
}

pub struct PackArchive {
    path: PathBuf,
    staging: Option<PathBuf>,
}

impl PackArchive {
    pub fn local(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            staging: None,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub async fn discard(self) {
        if let Some(staging) = self.staging {
            fs::discard(&staging).await;
        }
    }
}

impl Content {
    pub async fn read_pack(&self, archive: &Path) -> Result<PackManifest, ContentError> {
        read(archive).await
    }

    pub async fn pack_version(
        &self,
        request: &InstallRequest,
    ) -> Result<(Project, Version), ContentError> {
        let provider = self.providers.ready(&request.provider).await?;
        let version = self
            .pick(provider, request, ContentKind::Modpack, &Target::default())
            .await?;
        let project = self.project(&request.provider, &request.project_id).await?;
        Ok((project, version))
    }

    pub async fn download_pack(
        &self,
        project: &Project,
        version: &Version,
        on_progress: impl FnMut(Progress),
    ) -> Result<PackArchive, ContentError> {
        blocked(version, Some(project))?;
        let staging = self.staging("pack");
        let job = job(&staging, version)?;
        let path = job.dest.clone();
        if let Err(error) = self.downloader.run(vec![job], on_progress).await {
            fs::discard(&staging).await;
            return Err(error.into());
        }
        Ok(PackArchive {
            path,
            staging: Some(staging),
        })
    }

    #[tracing::instrument(skip_all, fields(pack = %manifest.name))]
    pub async fn apply_pack(
        &self,
        root: &Path,
        archive: &Path,
        manifest: &PackManifest,
        previous: &[String],
        on_progress: impl FnMut(Progress),
    ) -> Result<Applied, ContentError> {
        let (jobs, mut applied, known) = self.plan_pack(root, manifest).await?;
        let (source, prefixes) = (archive.to_path_buf(), manifest.overrides.clone());
        applied.files.extend(
            tokio::task::spawn_blocking(move || bundled_packs(&source, &prefixes))
                .await
                .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
                .map_err(ContentError::io(archive))?,
        );
        remove_stale(root, previous, &applied.files).await;
        self.downloader.run(jobs, on_progress).await?;
        for (dir, version, project) in &known {
            self.remember(dir, version, project).await;
        }

        let (source, target, prefixes) = (
            archive.to_path_buf(),
            root.to_path_buf(),
            manifest.overrides.clone(),
        );
        tokio::task::spawn_blocking(move || overrides(&source, &target, &prefixes))
            .await
            .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
            .map_err(ContentError::io(archive))?;
        tracing::info!(
            files = applied.files.len(),
            blocked = applied.blocked.len(),
            "pack applied"
        );
        Ok(applied)
    }

    async fn plan_pack(
        &self,
        root: &Path,
        manifest: &PackManifest,
    ) -> Result<(Vec<Job>, Applied, Vec<Known>), ContentError> {
        let mut applied = Applied::default();
        let mut jobs = Vec::new();
        let mut known = Vec::new();
        let mut refs = Vec::new();

        for entry in &manifest.files {
            match entry {
                PackEntry::Direct {
                    path,
                    url,
                    sha1,
                    size,
                } => {
                    let relative = fs::contained(Path::new(path))
                        .ok_or_else(|| ContentError::InvalidName(path.clone()))?;
                    let mut job = Job::new(url.clone(), placed(root.join(&relative)));
                    if *size > 0 {
                        job = job.size(*size);
                    }
                    if let Some(sha1) = sha1 {
                        job = job.checksum(Checksum::Sha1(sha1.clone()));
                    }
                    jobs.push(job);
                    applied.files.push(slashed(&relative));
                }
                PackEntry::CurseForge(file) => refs.push(*file),
            }
        }
        if refs.is_empty() {
            return Ok((jobs, applied, known));
        }

        for file in self.providers.curseforge.pack_files(&refs).await? {
            let folder = match file.kind {
                Some(ContentKind::ResourcePack) => RESOURCE_PACKS,
                Some(ContentKind::ShaderPack) => "shaderpacks",
                Some(ContentKind::Mod) | None => "mods",
                Some(kind) => {
                    tracing::warn!(%kind, file = %file.version.file.name, "skipping pack file without a client folder");
                    continue;
                }
            };
            if file.version.file.url.is_none() {
                applied.blocked.push(Blocked {
                    name: file
                        .project
                        .as_ref()
                        .map_or_else(|| file.version.file.name.clone(), |p| p.title.clone()),
                    url: file
                        .project
                        .as_ref()
                        .map(|p| p.url.clone())
                        .unwrap_or_default(),
                });
                continue;
            }
            let dir = root.join(folder);
            let mut download = job(&dir, &file.version)?;
            download.dest = placed(download.dest);
            jobs.push(download);
            applied
                .files
                .push(format!("{folder}/{}", file.version.file.name));
            if let Some(project) = file.project {
                known.push((dir, file.version, project));
            }
        }
        Ok((jobs, applied, known))
    }
}

type Known = (PathBuf, Version, Project);

async fn remove_stale(root: &Path, previous: &[String], current: &[String]) {
    let current: HashSet<&str> = current.iter().map(String::as_str).collect();
    for stale in previous
        .iter()
        .filter(|path| !current.contains(path.as_str()))
    {
        let Some(relative) = fs::contained(Path::new(stale)) else {
            continue;
        };
        let path = root.join(relative);
        for candidate in [disabled(&path), path] {
            if let Err(error) = tokio::fs::remove_file(&candidate).await
                && error.kind() != io::ErrorKind::NotFound
            {
                tracing::warn!(path = %candidate.display(), %error, "failed to remove stale pack file");
            }
        }
    }
}

fn bundled_packs(archive: &Path, prefixes: &[String]) -> io::Result<Vec<String>> {
    let zip = ZipArchive::new(BufReader::new(File::open(archive)?))?;
    Ok(zip
        .file_names()
        .flatten()
        .filter(|name| !name.ends_with('/'))
        .filter_map(|name| {
            prefixes
                .iter()
                .find_map(|prefix| Path::new(name.as_ref()).strip_prefix(prefix).ok())
                .and_then(fs::contained)
        })
        .filter(|path| path.starts_with(RESOURCE_PACKS))
        .map(|path| slashed(&path))
        .collect())
}

fn overrides(archive: &Path, root: &Path, prefixes: &[String]) -> io::Result<()> {
    let mut zip = ZipArchive::new(BufReader::new(File::open(archive)?))?;
    for prefix in prefixes {
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index)?;
            let Some(name) = entry.enclosed_name() else {
                continue;
            };
            let Some(relative) = name.strip_prefix(prefix).ok().and_then(fs::contained) else {
                continue;
            };
            let target = root.join(relative);
            if entry.is_dir() {
                std::fs::create_dir_all(&target)?;
                continue;
            }
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            io::copy(&mut entry, &mut File::create(placed(target))?)?;
        }
    }
    Ok(())
}

fn placed(path: PathBuf) -> PathBuf {
    let disabled = disabled(&path);
    if !path.exists() && disabled.exists() {
        disabled
    } else {
        path
    }
}

fn disabled(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(DISABLED);
    PathBuf::from(name)
}

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
