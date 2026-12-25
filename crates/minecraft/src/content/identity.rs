use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;
use ts_rs::TS;

use chrono::{DateTime, Utc};
use futures_util::future::join_all;
use futures_util::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::files::LocalFile;
use super::hash::{HashedFile, hashes};
use super::kind::entry;
use super::provider::{Project, Provider, ProviderId, Target, Version};
use super::{Content, ContentError, ContentKind, Location};
use crate::core::fs;

const UNKNOWN_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const INDEX_WRITES: usize = 16;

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

pub(super) type Matches = HashMap<String, Vec<Source>>;

pub(crate) struct Index {
    dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    source: Option<Source>,
    checked_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
struct Answers(HashMap<ProviderId, Answer>);

impl Answers {
    fn put(&mut self, provider: ProviderId, source: Option<Source>) {
        let answer = Answer {
            source,
            checked_at: Utc::now(),
        };
        self.0.insert(provider, answer);
    }

    fn source(&self, provider: &ProviderId) -> Option<&Source> {
        self.0.get(provider)?.source.as_ref()
    }

    fn recognized(&self) -> bool {
        self.0.values().any(|answer| answer.source.is_some())
    }

    fn lacks(&self, provider: &ProviderId) -> bool {
        self.0.get(provider).is_none_or(|answer| {
            let age = Utc::now().signed_duration_since(answer.checked_at);
            !self.recognized() && age.to_std().is_ok_and(|age| age >= UNKNOWN_TTL)
        })
    }
}

impl Index {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    async fn get(&self, key: &str) -> Answers {
        fs::read_json(&self.path(key)).await.unwrap_or_default()
    }

    async fn put(&self, key: &str, answers: &Answers) {
        let path = self.path(key);
        if let Err(error) = fs::write_json(&path, answers).await {
            tracing::warn!(path = %path.display(), %error, "failed to write content index");
        }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.json"))
    }
}

impl Content {
    pub(super) async fn identify(&self, local: &[LocalFile], kind: Option<ContentKind>) -> Matches {
        let files: Vec<&HashedFile> = local
            .iter()
            .filter_map(|file| file.hashed.as_ref())
            .collect();
        let mut known: HashMap<String, Answers> = HashMap::with_capacity(files.len());
        for file in &files {
            known.insert(file.key.clone(), self.index.get(&file.key).await);
        }
        let asked = join_all(self.providers.offering(kind).map(|provider| {
            let unknown: Vec<HashedFile> = files
                .iter()
                .filter(|file| known[&file.key].lacks(&provider.id()))
                .map(|file| (*file).clone())
                .collect();
            async move { ask(provider, unknown).await }
        }))
        .await;
        let mut changed = HashSet::new();
        for (provider, answers) in asked.into_iter().flatten() {
            for (key, source) in answers {
                if let Some(answers) = known.get_mut(&key) {
                    answers.put(provider.clone(), source);
                    changed.insert(key);
                }
            }
        }
        stream::iter(&changed)
            .for_each_concurrent(INDEX_WRITES, |key| self.index.put(key, &known[key]))
            .await;
        known
            .into_iter()
            .map(|(key, answers)| {
                let sources = self
                    .providers
                    .offering(kind)
                    .filter_map(|provider| answers.source(&provider.id()).cloned())
                    .collect();
                (key, sources)
            })
            .collect()
    }

    pub(super) async fn tracked(
        &self,
        owner: Uuid,
        matches: &Matches,
    ) -> Result<HashMap<String, Source>, ContentError> {
        let choices = self.choices.of(owner).await?;
        Ok(matches
            .iter()
            .filter_map(|(key, sources)| {
                let chosen = choices.get(key).and_then(|provider| {
                    sources
                        .iter()
                        .find(|source| source.provider.to_string() == *provider)
                });
                Some((key.clone(), chosen.or(sources.first())?.clone()))
            })
            .collect())
    }

    pub(super) async fn settled(&self, key: &str, kind: ContentKind) -> bool {
        let answers = self.index.get(key).await;
        answers.recognized()
            || !self
                .providers
                .offering(Some(kind))
                .any(|provider| answers.lacks(&provider.id()))
    }

    pub(super) async fn remember(
        &self,
        owner: Uuid,
        path: PathBuf,
        version: &Version,
        project: &Project,
    ) {
        let key = match HashedFile::read(path).await {
            Ok(file) => file.key,
            Err(error) => {
                tracing::warn!(%error, "failed to hash installed content");
                return;
            }
        };
        let mut answers = self.index.get(&key).await;
        answers.put(
            version.provider.clone(),
            Some(Source::new(project, version)),
        );
        self.index.put(&key, &answers).await;
        let provider = version.provider.to_string();
        if let Err(error) = self.choices.set(owner, &key, &provider).await {
            tracing::warn!(%error, "failed to save where installed content came from");
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn track(
        &self,
        location: &Location,
        file_name: &str,
        provider: &ProviderId,
    ) -> Result<(), ContentError> {
        let provider = self.providers.find(provider)?;
        if !self.contains(location, file_name).await? {
            return Err(ContentError::NotFound(file_name.to_owned()));
        }
        let path = entry(&location.dir, file_name)?;
        let (key, sources) = self.recognize(&path, Some(location.kind)).await?;
        if !sources
            .iter()
            .any(|source| source.provider == provider.id())
        {
            return Err(ContentError::NotPublished {
                name: file_name.to_owned(),
                provider: provider.name().to_owned(),
            });
        }
        self.choices
            .set(location.owner, &key, &provider.id().to_string())
            .await?;
        Ok(())
    }
}

async fn ask(
    provider: &dyn Provider,
    files: Vec<HashedFile>,
) -> Option<(ProviderId, Vec<(String, Option<Source>)>)> {
    if files.is_empty() || !provider.available().await {
        return None;
    }
    let mut found: HashMap<String, Source> = match sources(provider, &files).await {
        Ok(found) => found.into_iter().collect(),
        Err(error) => {
            tracing::warn!(provider = %provider.id(), %error, "content identification failed");
            return None;
        }
    };
    let answers = files
        .into_iter()
        .map(|file| {
            let source = found.remove(&file.key);
            (file.key, source)
        })
        .collect();
    Some((provider.id(), answers))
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
        .filter_map(|(key, version)| {
            let project = projects.get(&version.project_id)?;
            Some((key, Source::new(project, &version)))
        })
        .collect())
}

pub(super) async fn recognized(
    provider: &dyn Provider,
    files: &[HashedFile],
) -> Result<Vec<(String, Version)>, ContentError> {
    let hashed = hashes(files.to_vec(), provider.hash()).await?;
    let unique: HashSet<&String> = hashed.iter().map(|(hash, _)| hash).collect();
    let unique: Vec<String> = unique.into_iter().cloned().collect();
    let found: HashMap<String, Version> = provider.identify(&unique).await?.into_iter().collect();
    Ok(hashed
        .into_iter()
        .filter_map(|(hash, file)| {
            let version = found.get(&hash)?;
            let same = version
                .file
                .sha1()
                .is_none_or(|sha1| sha1.eq_ignore_ascii_case(&file.key));
            same.then(|| (file.key, version.clone()))
        })
        .collect())
}

pub(super) async fn updated(
    provider: &dyn Provider,
    installed: &[(HashedFile, Source)],
    kind: ContentKind,
    target: &Target,
) -> Result<Vec<(String, Version)>, ContentError> {
    let mut keys = HashMap::with_capacity(installed.len());
    let mut hashed = Vec::with_capacity(installed.len());
    let files = installed.iter().map(|(file, _)| file.clone()).collect();
    let found = hashes(files, provider.hash()).await?;
    for ((hash, file), (_, source)) in found.into_iter().zip(installed) {
        if keys.insert(hash.clone(), file.key).is_none() {
            hashed.push((hash, source.clone()));
        }
    }
    Ok(keyed(provider.updates(&hashed, kind, target).await?, &keys))
}

fn keyed(found: Vec<(String, Version)>, keys: &HashMap<String, String>) -> Vec<(String, Version)> {
    found
        .into_iter()
        .filter_map(|(hash, version)| Some((keys.get(&hash)?.clone(), version)))
        .collect()
}
