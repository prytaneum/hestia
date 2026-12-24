use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use ts_rs::TS;

use common::download::{Job, Progress};
use serde::{Deserialize, Serialize};

use super::files::{self, LocalFile, scan};
use super::hash::HashedFile;
use super::identity::{Matches, updated};
use super::kind::entry;
use super::provider::{
    Channel, Project, Provider, ProviderId, Target, Version, VersionFile, newest,
};
use super::{Content, ContentError, ContentKind, Location, Source};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstallRequest {
    pub provider: ProviderId,
    pub project_id: String,
    #[serde(default)]
    #[ts(optional)]
    pub version_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Planned {
    pub project_id: String,
    pub title: String,
    pub icon_url: Option<String>,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ContentUpdate")]
pub struct Update {
    pub file_name: String,
    pub version: Version,
}

struct Plan {
    versions: Vec<Version>,
    missing: BTreeSet<String>,
}

impl Content {
    #[tracing::instrument(skip(self, target, on_plan, on_progress))]
    pub async fn install(
        &self,
        location: &Location,
        target: &Target,
        request: &InstallRequest,
        on_plan: impl FnOnce(&[Planned]),
        on_progress: impl FnMut(Progress),
    ) -> Result<InstallReport, ContentError> {
        let Location { owner, kind, dir } = location;
        let kind = *kind;
        let provider = self.providers.ready(&request.provider).await?;
        if kind == ContentKind::Modpack || !provider.kinds().contains(&kind) {
            return Err(ContentError::Unsupported {
                provider: provider.name().to_owned(),
                kind,
            });
        }
        let primary = self.pick(provider, request, kind, target).await?;
        if kind == ContentKind::World {
            let project = self.project(&request.provider, &request.project_id).await?;
            blocked(&primary, Some(&project))?;
            let name = self
                .install_world(dir, &primary, &project.title, on_progress)
                .await?;
            return Ok(InstallReport {
                installed: vec![name],
                missing: Vec::new(),
            });
        }

        let local = scan(dir, kind).await?;
        let matches = self.identify(&local, Some(kind)).await;
        let existing: HashSet<String> = matches
            .values()
            .flatten()
            .filter(|source| source.provider == request.provider)
            .filter(|source| source.project_id != primary.project_id)
            .map(|source| source.project_id.clone())
            .collect();
        let titles: HashSet<String> = matches
            .values()
            .flatten()
            .map(|source| source.title.to_lowercase())
            .collect();
        let plan = resolve(provider, primary, kind, target, &existing, &titles).await?;
        let ids: Vec<String> = plan
            .versions
            .iter()
            .map(|version| version.project_id.clone())
            .chain(plan.missing.iter().cloned())
            .collect();
        let projects: HashMap<String, Project> = provider
            .projects(&ids)
            .await?
            .into_iter()
            .map(|project| (project.id.clone(), project))
            .collect();
        for version in &plan.versions {
            blocked(version, projects.get(&version.project_id))?;
        }
        on_plan(
            &plan
                .versions
                .iter()
                .map(|version| planned(version, projects.get(&version.project_id)))
                .collect::<Vec<_>>(),
        );

        let jobs = plan
            .versions
            .iter()
            .map(|version| job(dir, version))
            .collect::<Result<Vec<_>, _>>()?;
        self.downloader.run(jobs, on_progress).await?;

        let mut installed = Vec::new();
        for version in &plan.versions {
            let project = projects.get(&version.project_id);
            if let Some(project) = project {
                self.remember(*owner, dir.join(&version.file.name), version, project)
                    .await;
            }
            let replaced = |source: &Source| {
                source.provider == version.provider && source.project_id == version.project_id
            };
            replace(dir, &local, &matches, replaced, &version.file.name).await?;
            installed.push(project.map_or_else(|| version.file.name.clone(), |p| p.title.clone()));
        }
        tracing::info!(count = installed.len(), "content installed");
        Ok(InstallReport {
            installed,
            missing: plan
                .missing
                .iter()
                .map(|id| {
                    projects
                        .get(id)
                        .map_or_else(|| id.clone(), |p| p.title.clone())
                })
                .collect(),
        })
    }

    pub(super) async fn pick(
        &self,
        provider: &dyn Provider,
        request: &InstallRequest,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Version, ContentError> {
        let project = &request.project_id;
        let picked = match &request.version_id {
            Some(id) => provider.version(Some(project), id).await.map(Some),
            None => provider
                .versions(project, kind, target)
                .await
                .map(|versions| newest(versions, Channel::Release)),
        };
        let wanted = match &request.version_id {
            Some(version) => format!("{project} {version}"),
            None => project.clone(),
        };
        picked
            .map_err(|error| error.missing(wanted))?
            .ok_or_else(|| ContentError::NoCompatibleVersion {
                project: project.clone(),
            })
    }

    pub async fn updates(
        &self,
        location: &Location,
        target: &Target,
    ) -> Result<Vec<Update>, ContentError> {
        let local = scan(&location.dir, location.kind).await?;
        let matches = self.identify(&local, Some(location.kind)).await;
        let sources = self.tracked(location.owner, &matches).await?;
        let names: HashMap<&str, &str> = local
            .iter()
            .filter_map(|file| Some((file.hashed.as_ref()?.key.as_str(), file.file_name.as_str())))
            .collect();
        let mut updates = Vec::new();
        for provider in self.providers.all() {
            let installed: Vec<(HashedFile, Source)> = local
                .iter()
                .filter_map(|file| file.hashed.as_ref())
                .filter_map(|file| Some((file.clone(), sources.get(&file.key)?.clone())))
                .filter(|(_, source)| source.provider == provider.id())
                .collect();
            if installed.is_empty() || !provider.available().await {
                continue;
            }
            for (key, version) in updated(provider, &installed, location.kind, target).await? {
                let (Some(source), Some(name)) = (sources.get(&key), names.get(key.as_str()))
                else {
                    continue;
                };
                if version.id != source.version_id && version.project_id == source.project_id {
                    updates.push(Update {
                        file_name: (*name).to_owned(),
                        version,
                    });
                }
            }
        }
        Ok(updates)
    }
}

pub(super) fn job(dir: &Path, version: &Version) -> Result<Job, ContentError> {
    file_job(dir, &version.file)
}

pub(super) fn file_job(dir: &Path, file: &VersionFile) -> Result<Job, ContentError> {
    let url = file
        .url
        .clone()
        .ok_or_else(|| ContentError::NotFound(file.name.clone()))?;
    let mut job = Job::new(url, entry(dir, &file.name)?);
    if file.size > 0 {
        job = job.size(file.size);
    }
    if let Some(checksum) = &file.checksum {
        job = job.checksum(checksum.clone());
    }
    Ok(job)
}

pub(super) fn blocked(version: &Version, project: Option<&Project>) -> Result<(), ContentError> {
    if version.file.url.is_some() {
        return Ok(());
    }
    Err(ContentError::DistributionBlocked {
        project: project.map_or_else(|| version.project_id.clone(), |p| p.title.clone()),
        url: project.map(|p| p.url.clone()).unwrap_or_default(),
    })
}

async fn resolve(
    provider: &dyn Provider,
    primary: Version,
    kind: ContentKind,
    target: &Target,
    existing: &HashSet<String>,
    titles: &HashSet<String>,
) -> Result<Plan, ContentError> {
    let mut planned = HashSet::from([primary.project_id.clone()]);
    let mut versions = vec![primary.clone()];
    let mut missing = BTreeSet::new();
    let mut stack = vec![primary];
    while let Some(version) = stack.pop() {
        for dependency in &version.dependencies {
            let project = dependency.project_id.as_deref();
            let named = dependency.name.as_ref();
            if project.is_some_and(|id| existing.contains(id) || planned.contains(id))
                || named.is_some_and(|name| titles.contains(&name.to_lowercase()))
            {
                continue;
            }
            let found = match (dependency.version_id.as_deref(), project) {
                (Some(id), project) => provider.version(project, id).await.ok(),
                (None, Some(project)) => newest(
                    provider.versions(project, kind, target).await?,
                    Channel::Release,
                ),
                (None, None) => None,
            };
            match found {
                Some(found) if existing.contains(&found.project_id) => {}
                Some(found) if planned.insert(found.project_id.clone()) => {
                    versions.push(found.clone());
                    stack.push(found);
                }
                Some(_) => {}
                None => missing.extend(project.map(str::to_owned).or_else(|| named.cloned())),
            }
        }
    }
    Ok(Plan { versions, missing })
}

pub(super) async fn replace(
    dir: &Path,
    local: &[LocalFile],
    matches: &Matches,
    replaced: impl Fn(&Source) -> bool,
    keep: &str,
) -> Result<(), ContentError> {
    let mut disable = false;
    for file in local {
        let same_project = file
            .hashed
            .as_ref()
            .and_then(|hashed| matches.get(&hashed.key))
            .is_some_and(|sources| sources.iter().any(&replaced));
        if !same_project || file.file_name == keep {
            continue;
        }
        disable |= !file.enabled;
        files::remove(dir, &file.file_name).await?;
    }
    if disable {
        files::toggle(dir, keep, false).await?;
    }
    Ok(())
}

fn planned(version: &Version, project: Option<&Project>) -> Planned {
    Planned {
        project_id: version.project_id.clone(),
        title: project.map_or_else(|| version.file.name.clone(), |p| p.title.clone()),
        icon_url: project.and_then(|p| p.icon_url.clone()),
        version: version.number.clone(),
    }
}
