use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ts_rs::TS;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::files::LocalFile;
use super::hash::{HashKind, HashedFile, is_sha1};
use super::provider::{Project, Provider, ProviderId, Version};
use super::{Content, ContentError, ContentKind};
use crate::core::fs;

const UNKNOWN_TTL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ContentSource")]
pub struct Source {
    pub provider: ProviderId,
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub version: String,
    pub icon_url: Option<String>,
    pub url: String,
}

impl Source {
    pub fn new(project: &Project, version: &Version) -> Self {
        Self {
            provider: version.provider.clone(),
            project_id: version.project_id.clone(),
            version_id: version.id.clone(),
            title: project.title.clone(),
            version: version.number.clone(),
            icon_url: project.icon_url.clone(),
            url: project.url.clone(),
        }
    }
}

pub(crate) struct Index {
    dir: PathBuf,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    source: Option<Source>,
    checked_at: DateTime<Utc>,
}

impl Index {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    async fn get(&self, sha1: &str) -> Option<Option<Source>> {
        if !is_sha1(sha1) {
            return None;
        }
        let entry: Entry = fs::read_json(&self.path(sha1)).await?;
        match entry.source {
            Some(source) => Some(Some(source)),
            None => {
                let age = Utc::now().signed_duration_since(entry.checked_at);
                (age.to_std().is_ok_and(|age| age < UNKNOWN_TTL)).then_some(None)
            }
        }
    }

    pub(crate) async fn settled(&self, sha1: &str) -> bool {
        self.get(sha1).await.is_some()
    }

    async fn put(&self, sha1: &str, source: Option<&Source>) {
        if !is_sha1(sha1) {
            return;
        }
        let path = self.path(sha1);
        let entry = Entry {
            source: source.cloned(),
            checked_at: Utc::now(),
        };
        if let Err(error) = fs::write_json(&path, &entry).await {
            tracing::warn!(path = %path.display(), %error, "failed to write content index");
        }
    }

    fn path(&self, sha1: &str) -> PathBuf {
        self.dir.join(format!("{}.json", sha1.to_ascii_lowercase()))
    }
}

impl Content {
    pub(super) async fn identify(
        &self,
        local: &[LocalFile],
        kind: Option<ContentKind>,
    ) -> HashMap<String, Source> {
        let mut known = HashMap::new();
        let mut unknown: Vec<HashedFile> = Vec::new();
        for file in local.iter().filter_map(|file| file.hashed.as_ref()) {
            match self.index.get(&file.sha1).await {
                Some(Some(source)) => {
                    known.insert(file.sha1.clone(), source);
                }
                Some(None) => {}
                None => unknown.push(file.clone()),
            }
        }
        if unknown.is_empty() {
            return known;
        }
        let mut complete = true;
        for provider in self
            .providers
            .all()
            .filter(|provider| kind.is_none_or(|kind| provider.kinds().contains(&kind)))
        {
            if unknown.is_empty() {
                break;
            }
            if !provider.available().await {
                complete = false;
                continue;
            }
            match sources(provider, &unknown).await {
                Ok(found) => {
                    for (sha1, source) in found {
                        self.index.put(&sha1, Some(&source)).await;
                        known.insert(sha1, source);
                    }
                    unknown.retain(|file| !known.contains_key(&file.sha1));
                }
                Err(error) => {
                    tracing::warn!(provider = %provider.id(), %error, "content identification failed");
                    complete = false;
                }
            }
        }
        if complete {
            for file in &unknown {
                self.index.put(&file.sha1, None).await;
            }
        }
        known
    }

    pub(super) async fn remember(&self, dir: &Path, version: &Version, project: &Project) {
        let sha1 = match version.file.sha1() {
            Some(sha1) => sha1.to_ascii_lowercase(),
            None => match HashKind::Sha1.of(&dir.join(&version.file.name)).await {
                Ok(sha1) => sha1,
                Err(error) => {
                    tracing::warn!(%error, "failed to hash installed content");
                    return;
                }
            },
        };
        self.index
            .put(&sha1, Some(&Source::new(project, version)))
            .await;
    }
}

async fn sources(
    provider: &dyn Provider,
    files: &[HashedFile],
) -> Result<Vec<(String, Source)>, ContentError> {
    let matches = recognized(provider, files).await?;
    let ids: Vec<String> = matches
        .iter()
        .map(|(_, version)| version.project_id.clone())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let projects: HashMap<String, Project> = provider
        .projects(&ids)
        .await?
        .into_iter()
        .map(|project| (project.id.clone(), project))
        .collect();
    Ok(matches
        .into_iter()
        .filter_map(|(sha1, version)| {
            let project = projects.get(&version.project_id)?;
            Some((sha1, Source::new(project, &version)))
        })
        .collect())
}

pub(super) async fn recognized(
    provider: &dyn Provider,
    files: &[HashedFile],
) -> Result<Vec<(String, Version)>, ContentError> {
    let mut sha1s = HashMap::with_capacity(files.len());
    for file in files {
        sha1s.insert(file.hash(provider.hash()).await?, file.sha1.clone());
    }
    let hashes: Vec<String> = sha1s.keys().cloned().collect();
    let found = provider.identify(&hashes).await?;
    Ok(found
        .into_iter()
        .filter_map(|(hash, version)| Some((sha1s.get(&hash)?.clone(), version)))
        .collect())
}
