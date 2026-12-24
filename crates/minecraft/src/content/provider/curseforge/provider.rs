use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use common::http::Client;
use common::pagination::Paginated;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::key::{KeyStatus, KeyStore};
use super::wire::{
    BUKKIT, CategoryWire, Data, FileIndex, FileWire, Fingerprints, ModWire, SearchResponse,
    channel, loader_code,
};
use crate::content::files::Hashes;
use crate::content::provider::{
    Category, Channel, Project, ProjectDetails, Provider, ProviderId, SearchQuery, Sort, Target,
    Version, VersionFile, filters_loader, http,
};
use crate::content::{ContentError, ContentKind, Source};

const API: &str = "https://api.curseforge.com/v1";
const MINECRAFT: u32 = 432;
const MAX_PAGE: u32 = 50;
const MAX_INDEX: u32 = 10_000;
const BATCH: usize = 500;
const MAX_CATEGORIES: usize = 10;
const MAX_GAME_VERSIONS: usize = 4;

const CLASSES: [(ContentKind, u32); 7] = [
    (ContentKind::Mod, 6),
    (ContentKind::Plugin, 5),
    (ContentKind::ResourcePack, 12),
    (ContentKind::World, 17),
    (ContentKind::ShaderPack, 6552),
    (ContentKind::DataPack, 6945),
    (ContentKind::Modpack, 4471),
];

pub(crate) struct CurseForge {
    http: Client,
    keys: KeyStore,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PackFileRef {
    pub project_id: u64,
    pub file_id: u64,
}

#[derive(Debug, Clone)]
pub(crate) struct PackFile {
    pub kind: Option<ContentKind>,
    pub project: Option<Project>,
    pub client_only: bool,
    pub version: Version,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModIds<'a> {
    mod_ids: &'a [u64],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileIds<'a> {
    file_ids: &'a [u64],
}

#[derive(Serialize)]
struct FingerprintLookup<'a> {
    fingerprints: &'a [u32],
}

impl CurseForge {
    pub(crate) fn new(http: Client, keys: KeyStore) -> Self {
        Self { http, keys }
    }

    pub(crate) async fn key_status(&self) -> Result<KeyStatus, ContentError> {
        self.keys.status().await
    }

    pub(crate) async fn set_key(&self, value: Option<&str>) -> Result<(), ContentError> {
        let value = value.map(str::trim).filter(|value| !value.is_empty());
        if let Some(candidate) = value {
            http::json::<serde_json::Value>(
                &ProviderId::CURSEFORGE,
                self.http
                    .get(format!("{API}/games/{MINECRAFT}"))
                    .header("x-api-key", candidate),
            )
            .await
            .map_err(rejected_key)?;
        }
        self.keys.store(value).await
    }

    pub(crate) async fn pack_files(
        &self,
        refs: &[PackFileRef],
    ) -> Result<Vec<PackFile>, ContentError> {
        let file_ids: Vec<u64> = refs.iter().map(|file| file.file_id).collect();
        let mod_ids: Vec<u64> = refs.iter().map(|file| file.project_id).collect();
        let mut mods: HashMap<u64, ModWire> = self
            .mods(&mod_ids)
            .await?
            .into_iter()
            .map(|wire| (wire.id, wire))
            .collect();
        Ok(self
            .files(&file_ids)
            .await?
            .into_iter()
            .map(|file| {
                let wire = mods.remove(&file.mod_id);
                PackFile {
                    kind: wire.as_ref().and_then(|wire| kind_of(wire.class_id?)),
                    project: wire.map(ModWire::project),
                    client_only: file.client_only(),
                    version: file.version(),
                }
            })
            .collect())
    }

    async fn key(&self) -> Result<String, ContentError> {
        self.keys.resolve().await?.ok_or(ContentError::MissingKey)
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ContentError> {
        let request = self
            .http
            .get(format!("{API}{path}"))
            .header("x-api-key", self.key().await?)
            .query(query);
        http::json(&ProviderId::CURSEFORGE, request)
            .await
            .map_err(rejected_key)
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, ContentError> {
        let request = self
            .http
            .post(format!("{API}{path}"))
            .header("x-api-key", self.key().await?)
            .json(body);
        http::json(&ProviderId::CURSEFORGE, request)
            .await
            .map_err(rejected_key)
    }

    async fn mods(&self, ids: &[u64]) -> Result<Vec<ModWire>, ContentError> {
        let mut mods = Vec::new();
        for chunk in ids.chunks(BATCH) {
            let found: Data<Vec<ModWire>> = self.post("/mods", &ModIds { mod_ids: chunk }).await?;
            mods.extend(found.data);
        }
        Ok(mods)
    }

    async fn files(&self, ids: &[u64]) -> Result<Vec<FileWire>, ContentError> {
        let mut files = Vec::new();
        for chunk in ids.chunks(BATCH) {
            let found: Data<Vec<FileWire>> = self
                .post("/mods/files", &FileIds { file_ids: chunk })
                .await?;
            files.extend(found.data);
        }
        Ok(files)
    }

    async fn releases(&self, files: Vec<FileWire>) -> Result<Vec<Version>, ContentError> {
        let ids: Vec<u64> = files.iter().filter_map(FileWire::server_pack).collect();
        let packs: HashMap<u64, VersionFile> = self
            .files(&ids)
            .await?
            .into_iter()
            .map(|file| (file.id, file.version().file))
            .collect();
        Ok(files
            .into_iter()
            .map(|file| {
                let server_pack = file.server_pack().and_then(|id| packs.get(&id));
                Version {
                    server_pack: server_pack.filter(|file| file.url.is_some()).cloned(),
                    ..file.version()
                }
            })
            .collect())
    }
}

#[async_trait]
impl Provider for CurseForge {
    fn id(&self) -> ProviderId {
        ProviderId::CURSEFORGE
    }

    fn kinds(&self) -> &'static [ContentKind] {
        &[
            ContentKind::Mod,
            ContentKind::Plugin,
            ContentKind::ResourcePack,
            ContentKind::ShaderPack,
            ContentKind::DataPack,
            ContentKind::World,
            ContentKind::Modpack,
        ]
    }

    fn sorts(&self) -> &'static [Sort] {
        &[
            Sort::Relevance,
            Sort::Downloads,
            Sort::Newest,
            Sort::Updated,
        ]
    }

    async fn available(&self) -> bool {
        matches!(self.keys.resolve().await, Ok(Some(_)))
    }

    async fn categories(&self, kind: ContentKind) -> Result<Vec<Category>, ContentError> {
        let class = class(kind);
        let found: Data<Vec<CategoryWire>> = self
            .get(
                "/categories",
                &[
                    ("gameId", MINECRAFT.to_string()),
                    ("classId", class.to_string()),
                ],
            )
            .await?;
        let names: HashMap<u64, String> = found
            .data
            .iter()
            .map(|category| (category.id, category.name.clone()))
            .collect();
        let mut categories: Vec<Category> = found
            .data
            .into_iter()
            .filter(|category| !category.is_class.unwrap_or(false))
            .map(|category| {
                let group = category
                    .parent_category_id
                    .filter(|parent| *parent != u64::from(class))
                    .and_then(|parent| names.get(&parent).cloned());
                category.category(group)
            })
            .collect();
        categories.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.name.cmp(&b.name)));
        Ok(categories)
    }

    async fn details(&self, project: &str) -> Result<ProjectDetails, ContentError> {
        let ids = [numeric(project)?];
        let path = format!("/mods/{}/description", ids[0]);
        let (body, mods) =
            tokio::try_join!(self.get::<Data<String>>(&path, &[]), self.mods(&ids),)?;
        let wire = mods
            .into_iter()
            .next()
            .ok_or_else(|| ContentError::NotFound(project.to_owned()))?;
        Ok(wire.details(body.data))
    }

    async fn search(&self, query: &SearchQuery) -> Result<Paginated<Project>, ContentError> {
        let page = query.page.capped(MAX_PAGE);
        let offset = page.offset();
        if offset + u64::from(page.size()) > u64::from(MAX_INDEX) {
            return Ok(Paginated::new(Vec::new(), page, u64::from(MAX_INDEX)));
        }
        let single = match query.kinds.as_slice() {
            [kind] => Some(*kind),
            _ => None,
        };
        let bukkit = |loaders: &[String]| loaders.iter().any(|loader| loader == BUKKIT);
        if single == Some(ContentKind::Plugin)
            && !filters_loader(ContentKind::Plugin, &query.target).is_none_or(bukkit)
        {
            return Ok(Paginated::new(Vec::new(), page, 0));
        }
        let mut params = vec![
            ("gameId", MINECRAFT.to_string()),
            ("sortField", sort_field(query.sort).to_string()),
            ("sortOrder", "desc".to_owned()),
            ("index", offset.to_string()),
            ("pageSize", page.size().to_string()),
        ];
        let text = query.text.trim();
        if !text.is_empty() {
            params.push(("searchFilter", text.to_owned()));
        }
        let games: Vec<String> = query
            .target
            .game_versions()
            .into_iter()
            .take(MAX_GAME_VERSIONS)
            .collect();
        if !games.is_empty() {
            params.push((
                "gameVersions",
                serde_json::to_string(&games).unwrap_or_default(),
            ));
        }
        if let Some(kind) = single {
            params.push(("classId", class(kind).to_string()));
            let codes: Vec<u8> = filters_loader(kind, &query.target)
                .unwrap_or_default()
                .iter()
                .filter_map(|name| loader_code(name))
                .collect();
            if !codes.is_empty() {
                params.push((
                    "modLoaderTypes",
                    serde_json::to_string(&codes).unwrap_or_default(),
                ));
            }
        }
        let mut categories = numbers(query.categories.iter().flatten());
        categories.truncate(MAX_CATEGORIES);
        if single.is_some() && !categories.is_empty() {
            params.push((
                "categoryIds",
                serde_json::to_string(&categories).unwrap_or_default(),
            ));
        }
        let response: SearchResponse = self.get("/mods/search", &params).await?;
        Ok(Paginated::new(
            response
                .data
                .into_iter()
                .filter(|wire| fits(wire, &query.kinds, &query.target))
                .map(ModWire::project)
                .collect(),
            page,
            response.pagination.total_count.min(u64::from(MAX_INDEX)),
        ))
    }

    async fn projects(&self, ids: &[String]) -> Result<Vec<Project>, ContentError> {
        let ids = numbers(ids);
        Ok(self
            .mods(&ids)
            .await?
            .into_iter()
            .map(ModWire::project)
            .collect())
    }

    async fn versions(
        &self,
        project: &str,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<Version>, ContentError> {
        let path = format!("/mods/{}/files", numeric(project)?);
        let games = target.game_versions();
        let mut files = Vec::new();
        for game in games
            .iter()
            .map(Some)
            .chain(games.is_empty().then_some(None))
        {
            let mut params = vec![("pageSize", MAX_PAGE.to_string())];
            if let Some(game) = game {
                params.push(("gameVersion", game.clone()));
            }
            let found: Data<Vec<FileWire>> = self.get(&path, &params).await?;
            files.extend(found.data);
        }
        let mut seen = HashSet::new();
        let accepted = filters_loader(kind, target);
        files.retain(|file| seen.insert(file.id));
        Ok(self
            .releases(files)
            .await?
            .into_iter()
            .filter(|version| !kind.needs_loader() || kind.accepts(&version.file.name, false))
            .filter(|version| {
                accepted.is_none_or(|accepted| {
                    version.loaders.is_empty()
                        || version.loaders.iter().any(|name| accepted.contains(name))
                })
            })
            .collect())
    }

    async fn version(&self, project: Option<&str>, id: &str) -> Result<Version, ContentError> {
        let project = project.ok_or_else(|| ContentError::NotFound(id.to_owned()))?;
        let file: Data<FileWire> = self
            .get(
                &format!("/mods/{}/files/{}", numeric(project)?, numeric(id)?),
                &[],
            )
            .await?;
        self.releases(vec![file.data])
            .await?
            .pop()
            .ok_or_else(|| ContentError::NotFound(id.to_owned()))
    }

    async fn identify(&self, files: &[Hashes]) -> Result<Vec<(String, Version)>, ContentError> {
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let fingerprints: Vec<u32> = files.iter().map(|file| file.fingerprint).collect();
        let by_fingerprint: HashMap<u64, &str> = files
            .iter()
            .map(|file| (u64::from(file.fingerprint), file.sha1.as_str()))
            .collect();
        let found: Data<Fingerprints> = self
            .post(
                &format!("/fingerprints/{MINECRAFT}"),
                &FingerprintLookup {
                    fingerprints: &fingerprints,
                },
            )
            .await?;
        Ok(found
            .data
            .exact_matches
            .into_iter()
            .filter_map(|found| {
                let sha1 = (*by_fingerprint.get(&found.file.file_fingerprint)?).to_owned();
                Some((sha1, found.file.version()))
            })
            .collect())
    }

    async fn updates(
        &self,
        installed: &[(String, Source)],
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<(String, Version)>, ContentError> {
        let ids = numbers(installed.iter().map(|(_, source)| &source.project_id));
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let current = numbers(installed.iter().map(|(_, source)| &source.version_id));
        let (mods, current) = tokio::try_join!(self.mods(&ids), self.files(&current))?;
        let channels: HashMap<String, Channel> = current
            .into_iter()
            .map(FileWire::version)
            .map(|version| (version.id, version.channel))
            .collect();
        let games = target.game_versions();
        let accepted = filters_loader(kind, target);
        let fitting: HashMap<String, Vec<&FileIndex>> = mods
            .iter()
            .map(|wire| {
                let indexes = wire
                    .latest_files_indexes
                    .iter()
                    .filter(|index| matches(index, &games, accepted))
                    .collect();
                (wire.id.to_string(), indexes)
            })
            .collect();
        let latest: Vec<(&str, u64)> = installed
            .iter()
            .filter_map(|(sha1, source)| {
                let from = channels
                    .get(&source.version_id)
                    .copied()
                    .unwrap_or(Channel::Release);
                let file = newest_file(fitting.get(&source.project_id)?, from)?;
                Some((sha1.as_str(), file))
            })
            .collect();
        let wanted: HashSet<u64> = latest.iter().map(|(_, file)| *file).collect();
        let versions: HashMap<u64, Version> = self
            .files(&wanted.into_iter().collect::<Vec<_>>())
            .await?
            .into_iter()
            .map(|file| (file.id, file.version()))
            .collect();
        Ok(latest
            .into_iter()
            .filter_map(|(sha1, file)| Some((sha1.to_owned(), versions.get(&file)?.clone())))
            .collect())
    }
}

fn newest_file(indexes: &[&FileIndex], from: Channel) -> Option<u64> {
    from.widening().find_map(|allowed| {
        indexes
            .iter()
            .filter(|index| channel(index.release_type) <= allowed)
            .map(|index| index.file_id)
            .max()
    })
}

fn class(kind: ContentKind) -> u32 {
    CLASSES
        .iter()
        .find(|(candidate, _)| *candidate == kind)
        .map_or(6, |(_, id)| *id)
}

pub(super) fn kind_of(class: u32) -> Option<ContentKind> {
    CLASSES
        .iter()
        .find(|(_, id)| *id == class)
        .map(|(kind, _)| *kind)
}

fn fits(wire: &ModWire, kinds: &[ContentKind], target: &Target) -> bool {
    let Some(kind) = wire.class_id.and_then(kind_of) else {
        return false;
    };
    if !kinds.contains(&kind) {
        return false;
    }
    if kinds.len() == 1 {
        return true;
    }
    let games = target.game_versions();
    let accepted = filters_loader(kind, target);
    wire.latest_files_indexes
        .iter()
        .any(|index| matches(index, &games, accepted))
}

fn matches(index: &FileIndex, games: &[String], accepted: Option<&[String]>) -> bool {
    (games.is_empty() || games.contains(&index.game_version))
        && accepted.is_none_or(|accepted| {
            index
                .loader()
                .is_none_or(|name| accepted.iter().any(|loader| loader == name))
        })
}

fn sort_field(sort: Sort) -> u8 {
    match sort {
        Sort::Relevance | Sort::Follows => 2,
        Sort::Downloads => 6,
        Sort::Newest => 11,
        Sort::Updated => 3,
    }
}

fn rejected_key(error: ContentError) -> ContentError {
    match error {
        ContentError::Service {
            status: 401 | 403, ..
        } => ContentError::InvalidKey,
        error => error,
    }
}

fn numeric(id: &str) -> Result<u64, ContentError> {
    id.parse()
        .map_err(|_| ContentError::NotFound(id.to_owned()))
}

fn numbers<'a>(ids: impl IntoIterator<Item = &'a String>) -> Vec<u64> {
    ids.into_iter().filter_map(|id| id.parse().ok()).collect()
}
