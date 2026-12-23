use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use ts_rs::TS;

use common::download::{Checksum, Job, Progress};
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use super::manifest::{PackEntry, PackManifest, read};
use crate::content::files::DISABLED;
use crate::content::install::{blocked, job};
use crate::content::provider::{PackFile, Project, Target, Version};
use crate::content::{
    Content, ContentError, ContentKind, InstallRequest, ProviderId, Received, newest,
};
use crate::core::fs;
use crate::game::Side;

const RESOURCE_PACKS: &str = "resourcepacks";
const SHADER_PACKS: &str = "shaderpacks";
const MODS: &str = "mods";

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Blocked {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct Applied {
    pub files: Vec<String>,
    pub blocked: Vec<Blocked>,
    pub skipped: Vec<String>,
}

pub struct PackArchive {
    path: PathBuf,
    staging: Option<PathBuf>,
}

impl From<Received> for PackArchive {
    fn from(received: Received) -> Self {
        let path = received.path().to_path_buf();
        Self {
            staging: path.parent().map(Path::to_path_buf),
            path,
        }
    }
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
    pub async fn read_pack(
        &self,
        archive: &Path,
        side: Side,
    ) -> Result<PackManifest, ContentError> {
        read(archive, side).await
    }

    pub async fn pack_update(
        &self,
        provider: &ProviderId,
        project: &str,
        current: &str,
    ) -> Result<Option<Version>, ContentError> {
        let versions = self
            .versions(provider, project, ContentKind::Modpack, &Target::default())
            .await?;
        Ok(newest(versions).filter(|version| version.id != current))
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
        let overridden = overridden(archive, manifest).await?;
        applied.files.extend(tracked(&overridden, manifest.side));
        if manifest.side == Side::Server {
            let paths = applied.files.iter().chain(previous).map(PathBuf::from);
            for path in paths.chain(overridden) {
                let target = root.join(&path);
                if !fs::is_inside(root, &target)
                    .await
                    .map_err(ContentError::io(&target))?
                {
                    return Err(ContentError::InvalidName(slashed(&path)));
                }
            }
        }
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
        fs::blocking(move || overrides(&source, &target, &prefixes))
            .await
            .map_err(ContentError::io(archive))?;
        tracing::info!(
            files = applied.files.len(),
            blocked = applied.blocked.len(),
            "pack applied"
        );
        Ok(applied)
    }

    pub async fn pack_files(
        &self,
        root: &Path,
        archive: &Path,
        manifest: &PackManifest,
    ) -> Result<Vec<String>, ContentError> {
        let (_, mut applied, _) = self.plan_pack(root, manifest).await?;
        let overridden = overridden(archive, manifest).await?;
        applied.files.extend(tracked(&overridden, manifest.side));
        Ok(applied.files)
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

        let mut files = self.providers.curseforge.pack_files(&refs).await?;
        if manifest.side == Side::Server {
            applied.skipped = self.drop_client_files(&mut files).await;
        }
        for file in files {
            let folder = match file.kind {
                Some(ContentKind::ResourcePack) => RESOURCE_PACKS,
                Some(ContentKind::ShaderPack) => SHADER_PACKS,
                Some(ContentKind::Mod) | None => MODS,
                Some(kind) => {
                    tracing::warn!(%kind, file = %file.version.file.name, "skipping pack file without a folder");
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

    async fn drop_client_files(&self, files: &mut Vec<PackFile>) -> Vec<String> {
        files.retain(|file| {
            !matches!(
                file.kind,
                Some(ContentKind::ResourcePack | ContentKind::ShaderPack)
            )
        });
        let hashes = files
            .iter()
            .filter_map(|file| file.version.file.sha1.as_deref())
            .collect();
        let client_only = self
            .providers
            .modrinth
            .client_only(hashes)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "cannot tell which mods only run on clients");
                HashSet::new()
            });
        files
            .extract_if(.., |file| {
                file.client_only
                    || file
                        .version
                        .file
                        .sha1
                        .as_ref()
                        .is_some_and(|sha1| client_only.contains(sha1))
            })
            .map(|file| {
                file.project
                    .map_or(file.version.file.name, |project| project.title)
            })
            .collect()
    }
}

type Known = (PathBuf, Version, Project);

async fn overridden(archive: &Path, manifest: &PackManifest) -> Result<Vec<PathBuf>, ContentError> {
    let (source, prefixes) = (archive.to_path_buf(), manifest.overrides.clone());
    fs::blocking(move || override_paths(&source, &prefixes))
        .await
        .map_err(ContentError::io(archive))
}

fn tracked(overridden: &[PathBuf], side: Side) -> impl Iterator<Item = String> {
    overridden
        .iter()
        .filter(move |path| {
            path.starts_with(RESOURCE_PACKS) || (side == Side::Server && path.starts_with(MODS))
        })
        .map(|path| slashed(path))
}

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

fn override_paths(archive: &Path, prefixes: &[String]) -> io::Result<Vec<PathBuf>> {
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
        .collect())
}

fn overrides(archive: &Path, root: &Path, prefixes: &[String]) -> io::Result<()> {
    let mut zip = ZipArchive::new(BufReader::new(File::open(archive)?))?;
    for prefix in prefixes {
        fs::unzip(&mut zip, Path::new(prefix), root, placed, |_| Ok(()))?;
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
