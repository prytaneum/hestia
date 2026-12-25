use std::pin::pin;
use std::time::Duration;

use async_trait::async_trait;
use common::http::Client;
use common::pagination::Paginated;
use futures_util::{StreamExt, TryStreamExt, stream};
use serde::de::DeserializeOwned;

use super::wire::{FOLIA, FOLIA_TAG, PAPER, PLATFORM, Page, ProjectWire, VersionWire};
use crate::content::hash::HashKind;
use crate::content::provider::{
    Category, Channel, Project, ProjectDetails, Provider, ProviderId, SearchQuery, Sort, Target,
    Version, filters_loader, http, label, newest,
};
use crate::content::{ContentError, ContentKind, Source};

const NAME: &str = "Hangar";
const API: &str = "https://hangar.papermc.io/api/v1";
const RELEASES: &str = "Release";
const MAX_PROJECTS: u32 = 50;
const MAX_VERSIONS: usize = 25;
const MAX_IDENTIFY_PAGES: usize = 40;
const CONCURRENCY: usize = 12;
const PAGE_CONCURRENCY: usize = 4;
const RATE_LIMITED: u16 = 429;
const RATE_LIMIT_DELAY: Duration = Duration::from_secs(2);
const MAX_RATE_LIMIT_WAITS: usize = 30;

const CATEGORIES: [&str; 10] = [
    "admin_tools",
    "chat",
    "dev_tools",
    "economy",
    "gameplay",
    "games",
    "misc",
    "protection",
    "role_playing",
    "world_management",
];

pub(crate) struct Hangar {
    http: Client,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Platform {
    Paper,
    Folia,
}

impl Hangar {
    pub(crate) fn new(http: Client) -> Self {
        Self { http }
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ContentError> {
        let mut waits = 0;
        loop {
            let request = self.http.get(format!("{API}{path}")).query(query);
            match http::json(NAME, request).await {
                Err(ContentError::Service {
                    status: RATE_LIMITED,
                    ..
                }) if waits < MAX_RATE_LIMIT_WAITS => {
                    waits += 1;
                    tracing::debug!(path, waits, "waiting for Hangar's rate limit");
                    tokio::time::sleep(RATE_LIMIT_DELAY).await;
                }
                result => return result,
            }
        }
    }

    async fn find(&self, project: &str) -> Result<ProjectWire, ContentError> {
        self.get(&format!("/projects/{project}"), &[]).await
    }

    async fn page(
        &self,
        project: &str,
        filters: &[(&str, String)],
        offset: usize,
    ) -> Result<Page<VersionWire>, ContentError> {
        let mut query = vec![
            ("platform", PLATFORM.to_owned()),
            ("limit", MAX_VERSIONS.to_string()),
            ("offset", offset.to_string()),
        ];
        query.extend_from_slice(filters);
        self.get(&format!("/projects/{project}/versions"), &query)
            .await
    }

    async fn identify_one(&self, sha256: &str) -> Result<Option<Version>, ContentError> {
        let path = format!("/versions/hash/{sha256}");
        let Some(project) = found(self.get::<ProjectWire>(&path, &[]).await)? else {
            return Ok(None);
        };
        let folia = project.supports_folia();
        let id = project.id.to_string();
        let first = self.page(&id, &[], 0).await?;
        let pages = usize::try_from(first.pagination.count)
            .unwrap_or(usize::MAX)
            .div_ceil(MAX_VERSIONS)
            .min(MAX_IDENTIFY_PAGES);
        let rest = stream::iter(1..pages)
            .map(|page| self.page(&id, &[], page * MAX_VERSIONS))
            .buffered(PAGE_CONCURRENCY);
        let mut found = pin!(stream::iter([Ok(first)]).chain(rest));
        while let Some(page) = found.try_next().await? {
            let version = page
                .result
                .into_iter()
                .find(|version| version.has_file(sha256));
            if let Some(version) = version {
                return Ok(version.version(folia));
            }
        }
        Ok(None)
    }

    async fn update(
        &self,
        source: &Source,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Option<Version>, ContentError> {
        let Some(versions) = found(self.versions(&source.project_id, kind, target).await)? else {
            return Ok(None);
        };
        let listed = versions
            .iter()
            .find(|version| version.id == source.version_id)
            .map(|version| version.channel);
        let channel = match listed {
            Some(channel) => channel,
            None => found(
                self.version(Some(&source.project_id), &source.version_id)
                    .await,
            )?
            .map_or(Channel::Release, |version| version.channel),
        };
        Ok(newest(versions, channel))
    }
}

#[async_trait]
impl Provider for Hangar {
    fn id(&self) -> ProviderId {
        ProviderId::HANGAR
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn kinds(&self) -> &'static [ContentKind] {
        &[ContentKind::Plugin]
    }

    fn sorts(&self) -> &'static [Sort] {
        &[
            Sort::Relevance,
            Sort::Downloads,
            Sort::Follows,
            Sort::Newest,
            Sort::Updated,
        ]
    }

    async fn categories(&self, _kind: ContentKind) -> Result<Vec<Category>, ContentError> {
        Ok(CATEGORIES
            .iter()
            .map(|id| Category {
                id: (*id).to_owned(),
                name: label(id),
                group: None,
            })
            .collect())
    }

    async fn details(&self, project: &str) -> Result<ProjectDetails, ContentError> {
        let page = self.http.get(format!("{API}/pages/main/{project}"));
        let (wire, body) = tokio::try_join!(self.find(project), http::text(NAME, page))?;
        Ok(wire.details(body))
    }

    async fn search(&self, query: &SearchQuery) -> Result<Paginated<Project>, ContentError> {
        let page = query.page.capped(MAX_PROJECTS);
        let Some(platform) = platform(ContentKind::Plugin, &query.target) else {
            return Ok(Paginated::new(Vec::new(), page, 0));
        };
        let text = query.text.trim();
        let mut params = vec![
            ("platform", PLATFORM.to_owned()),
            ("limit", page.size().to_string()),
            ("offset", page.offset().to_string()),
        ];
        if platform == Platform::Folia {
            params.push(("tag", FOLIA_TAG.to_owned()));
        }
        if !text.is_empty() {
            params.push(("query", text.to_owned()));
        }
        if let Some(sort) = order(query.sort, !text.is_empty()) {
            params.push(("sort", sort.to_owned()));
        }
        params.extend(
            query
                .target
                .game_versions()
                .into_iter()
                .map(|game| ("version", game)),
        );
        params.extend(
            query
                .categories
                .iter()
                .flatten()
                .map(|category| ("category", category.clone())),
        );
        let found: Page<ProjectWire> = self.get("/projects", &params).await?;
        Ok(Paginated::new(
            found.result.into_iter().map(ProjectWire::project).collect(),
            page,
            found.pagination.count,
        ))
    }

    async fn projects(&self, ids: &[String]) -> Result<Vec<Project>, ContentError> {
        stream::iter(ids.to_vec())
            .map(|id| async move { found(self.find(&id).await) })
            .buffered(CONCURRENCY)
            .try_filter_map(|wire| async move { Ok(wire.map(ProjectWire::project)) })
            .try_collect()
            .await
    }

    async fn versions(
        &self,
        project: &str,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<Version>, ContentError> {
        let folia = match platform(kind, target) {
            None => return Ok(Vec::new()),
            Some(Platform::Paper) => false,
            Some(Platform::Folia) if self.find(project).await?.supports_folia() => true,
            Some(Platform::Folia) => return Ok(Vec::new()),
        };
        let games: Vec<(&str, String)> = target
            .game_versions()
            .into_iter()
            .map(|game| ("platformVersion", game))
            .collect();
        let mut released = games.clone();
        released.push(("channel", RELEASES.to_owned()));
        let (latest, released) = tokio::try_join!(
            self.page(project, &games, 0),
            self.page(project, &released, 0)
        )?;
        let mut versions: Vec<Version> = Vec::new();
        for version in latest
            .result
            .into_iter()
            .chain(released.result)
            .filter_map(|version| version.version(folia))
        {
            let usable = version.file.url.is_none() || kind.accepts(&version.file.name, false);
            if usable && !versions.iter().any(|known| known.id == version.id) {
                versions.push(version);
            }
        }
        Ok(versions)
    }

    async fn version(&self, project: Option<&str>, id: &str) -> Result<Version, ContentError> {
        let path = match project {
            Some(project) => format!("/projects/{project}/versions/{id}"),
            None => format!("/versions/{id}"),
        };
        self.get::<VersionWire>(&path, &[])
            .await?
            .version(false)
            .ok_or_else(|| ContentError::NotFound(id.to_owned()))
    }

    fn hash(&self) -> HashKind {
        HashKind::Sha256
    }

    async fn identify(&self, hashes: &[String]) -> Result<Vec<(String, Version)>, ContentError> {
        stream::iter(hashes.to_vec())
            .map(|sha256| async move {
                let version = self.identify_one(&sha256).await?;
                Ok(version.map(|version| (sha256, version)))
            })
            .buffered(CONCURRENCY)
            .try_filter_map(|found| async move { Ok(found) })
            .try_collect()
            .await
    }

    async fn updates(
        &self,
        installed: &[(String, Source)],
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<(String, Version)>, ContentError> {
        stream::iter(installed.to_vec())
            .map(|(hash, source)| async move {
                let version = self.update(&source, kind, target).await?;
                Ok(version.map(|version| (hash, version)))
            })
            .buffered(CONCURRENCY)
            .try_filter_map(|found| async move { Ok(found) })
            .try_collect()
            .await
    }
}

fn platform(kind: ContentKind, target: &Target) -> Option<Platform> {
    let Some(loaders) = filters_loader(kind, target) else {
        return Some(Platform::Paper);
    };
    let runs = |name: &str| loaders.iter().any(|loader| loader == name);
    if runs(PAPER) {
        Some(Platform::Paper)
    } else if runs(FOLIA) {
        Some(Platform::Folia)
    } else {
        None
    }
}

fn order(sort: Sort, has_text: bool) -> Option<&'static str> {
    match sort {
        Sort::Relevance if has_text => None,
        Sort::Relevance | Sort::Downloads => Some("-downloads"),
        Sort::Follows => Some("-stars"),
        Sort::Newest => Some("-newest"),
        Sort::Updated => Some("-updated"),
    }
}

fn found<T>(result: Result<T, ContentError>) -> Result<Option<T>, ContentError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(ContentError::Service { status: 404, .. }) => Ok(None),
        Err(error) => Err(error),
    }
}
