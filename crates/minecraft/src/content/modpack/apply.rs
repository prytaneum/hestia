use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use ts_rs::TS;

use common::download::{Checksum, Job, Progress};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::layer::{Layer, Layers};
use crate::content::files::DISABLED;
use crate::content::install::{blocked, file_job, job};
use crate::content::provider::{
    Channel, PackEntry, PackFile, PackManifest, Project, Target, Version,
};
use crate::content::{
    Content, ContentError, ContentKind, InstallRequest, ProviderId, Received, newest,
};
use crate::core::fs;
use crate::game::Side;

const SERVER_PACK: &str = "server";
const RESOURCE_PACKS: &str = "resourcepacks";
const SHADER_PACKS: &str = "shaderpacks";
pub(super) const MODS: &str = "mods";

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
    pub left_out: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Present {
    pub pack: Vec<String>,
    pub kept: Vec<PathBuf>,
}

impl Present {
    fn keeps(&self, path: &Path) -> bool {
        let path = PathBuf::from(path.to_string_lossy().to_lowercase());
        self.kept
            .iter()
            .any(|kept| path.starts_with(kept.to_string_lossy().to_lowercase()))
    }
}

#[derive(Debug, Clone)]
pub struct PackArchive {
    path: PathBuf,
    server: Option<PathBuf>,
    staging: Option<PathBuf>,
}

impl From<Received> for PackArchive {
    fn from(received: Received) -> Self {
        let path = received.path().to_path_buf();
        Self {
            staging: path.parent().map(Path::to_path_buf),
            path,
            server: None,
        }
    }
}

impl PackArchive {
    pub fn local(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            server: None,
            staging: None,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn server(&self) -> Option<&Path> {
        self.server.as_deref()
    }

    pub async fn discard(self) {
        if let Some(staging) = self.staging {
            fs::discard(&staging).await;
        }
    }
}

impl Content {
    pub async fn pack_update(
        &self,
        provider: &ProviderId,
        project: &str,
        current: &str,
    ) -> Result<Option<Version>, ContentError> {
        let versions = self
            .versions(provider, project, ContentKind::Modpack, &Target::default())
            .await?;
        let channel = versions
            .iter()
            .find(|version| version.id == current)
            .map_or(Channel::Release, |version| version.channel);
        Ok(newest(versions, channel).filter(|version| version.id != current))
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
            server: None,
            staging: Some(staging),
        })
    }

    pub async fn download_server_pack(
        &self,
        archive: &mut PackArchive,
        version: &Version,
        on_progress: impl FnMut(Progress),
    ) -> Result<(), ContentError> {
        let (Some(file), Some(staging)) = (&version.server_pack, &archive.staging) else {
            return Ok(());
        };
        let job = file_job(&staging.join(SERVER_PACK), file)?;
        let path = job.dest.clone();
        self.downloader.run(vec![job], on_progress).await?;
        archive.server = Some(path);
        Ok(())
    }

    #[tracing::instrument(skip_all, fields(pack = %manifest.name))]
    pub async fn apply_pack(
        &self,
        owner: Uuid,
        root: &Path,
        archive: &PackArchive,
        manifest: &PackManifest,
        present: &Present,
        on_progress: impl FnMut(Progress),
    ) -> Result<Applied, ContentError> {
        let Plan {
            layers,
            jobs,
            applied,
            known,
            mut overridden,
        } = self.plan_pack(root, archive, manifest).await?;
        overridden.retain(|path| !present.keeps(path));
        if manifest.side == Side::Server {
            let paths = applied.files.iter().chain(&present.pack).map(PathBuf::from);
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
        remove_stale(root, &present.pack, &applied.files).await;
        self.downloader.run(jobs, on_progress).await?;
        for (path, version, project) in known {
            self.remember(owner, path, &version, &project).await;
        }

        let (target, kept) = (root.to_path_buf(), present.clone());
        fs::blocking(move || unpack(&layers, &target, &kept))
            .await
            .map_err(ContentError::io(archive.path()))?;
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
        archive: &PackArchive,
        manifest: &PackManifest,
    ) -> Result<Vec<String>, ContentError> {
        let plan = self.plan_pack(root, archive, manifest).await?;
        Ok(plan.applied.files)
    }

    async fn plan_pack(
        &self,
        root: &Path,
        archive: &PackArchive,
        manifest: &PackManifest,
    ) -> Result<Plan, ContentError> {
        let (layers, overridden) = {
            let (archive, manifest) = (archive.clone(), manifest.clone());
            fs::blocking(move || {
                let layers = Layers::of(&archive, &manifest)?;
                let mut paths = Vec::new();
                for layer in &layers.all {
                    paths.extend(layer.paths()?);
                }
                io::Result::Ok((layers, paths))
            })
            .await
        }
        .map_err(ContentError::io(archive.path()))?;
        let (jobs, mut applied, known) = if layers.complete {
            Downloads::default()
        } else {
            self.plan_downloads(root, manifest).await?
        };
        applied.left_out = layers.left_out;
        applied.files.extend(tracked(&overridden, manifest.side));
        Ok(Plan {
            layers: layers.all,
            jobs,
            applied,
            known,
            overridden,
        })
    }

    async fn plan_downloads(
        &self,
        root: &Path,
        manifest: &PackManifest,
    ) -> Result<Downloads, ContentError> {
        let mut applied = Applied::default();
        let mut jobs = Vec::new();
        let mut known = Vec::new();
        let mut references = Vec::new();

        let direct = manifest.files.iter().filter_map(|entry| match entry {
            PackEntry::File { sha1, .. } => sha1.as_deref(),
            PackEntry::Project(_) => None,
        });
        let client_only = match manifest.side {
            Side::Server => self.client_only(&direct.collect::<Vec<_>>()).await,
            Side::Client => HashSet::new(),
        };
        for entry in &manifest.files {
            match entry {
                PackEntry::File {
                    path,
                    url,
                    sha1,
                    size,
                } => {
                    let relative = fs::contained(Path::new(path))
                        .ok_or_else(|| ContentError::InvalidName(path.clone()))?;
                    if sha1.as_ref().is_some_and(|sha1| client_only.contains(sha1)) {
                        let name = relative.file_name().unwrap_or_default();
                        applied.skipped.push(name.to_string_lossy().into_owned());
                        continue;
                    }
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
                PackEntry::Project(file) => references.push(file.clone()),
            }
        }
        if references.is_empty() {
            return Ok((jobs, applied, known));
        }

        let provider = self.providers.ready(&manifest.provider).await?;
        let mut files = provider.pack_files(&references).await?;
        if manifest.side == Side::Server {
            applied
                .skipped
                .extend(self.drop_client_files(&mut files).await);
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
            let path = download.dest.clone();
            jobs.push(download);
            applied
                .files
                .push(format!("{folder}/{}", file.version.file.name));
            if let Some(project) = file.project {
                known.push((path, file.version, project));
            }
        }
        Ok((jobs, applied, known))
    }

    async fn client_only(&self, sha1: &[&str]) -> HashSet<String> {
        let mut client_only = HashSet::new();
        for provider in self.providers.all() {
            if !provider.available().await {
                continue;
            }
            match provider.client_only(sha1).await {
                Ok(found) => client_only.extend(found),
                Err(error) => {
                    tracing::warn!(provider = provider.name(), %error, "cannot tell which mods only run on clients");
                }
            }
        }
        client_only
    }

    async fn drop_client_files(&self, files: &mut Vec<PackFile>) -> Vec<String> {
        files.retain(|file| {
            !matches!(
                file.kind,
                Some(ContentKind::ResourcePack | ContentKind::ShaderPack)
            )
        });
        let hashes: Vec<&str> = files
            .iter()
            .filter_map(|file| file.version.file.sha1())
            .collect();
        let client_only = self.client_only(&hashes).await;
        files
            .extract_if(.., |file| {
                file.client_only
                    || file
                        .version
                        .file
                        .sha1()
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
type Downloads = (Vec<Job>, Applied, Vec<Known>);

struct Plan {
    layers: Vec<Layer>,
    jobs: Vec<Job>,
    applied: Applied,
    known: Vec<Known>,
    overridden: Vec<PathBuf>,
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

fn unpack(layers: &[Layer], root: &Path, present: &Present) -> io::Result<()> {
    for layer in layers {
        layer.unpack(root, |path| {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            (!present.keeps(relative)).then(|| placed(path))
        })?;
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
