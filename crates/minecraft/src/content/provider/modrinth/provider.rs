use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use common::http::Client;
use common::pagination::Paginated;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::pack;
use super::wire::{CategoryWire, DetailsWire, ProjectWire, SearchResponse, SideWire, VersionWire};
use crate::content::hash::HashKind;
use crate::content::provider::{
    Category, Channel, Environment, PackManifest, Project, ProjectDetails, Provider, ProviderId,
    SearchQuery, Sort, Target, Version, filters_loader, http,
};
use crate::content::{ContentError, ContentKind, Source};
use crate::game::Side;

const NAME: &str = "Modrinth";
const API: &str = "https://api.modrinth.com/v2";
const ALGORITHM: &str = "sha1";
pub(super) const UNSUPPORTED: &str = "unsupported";
const SHADER_LOADERS: [&str; 4] = ["iris", "optifine", "canvas", "vanilla"];

pub(crate) struct Modrinth {
    http: Client,
}

#[derive(Serialize)]
struct HashLookup<'a> {
    hashes: Vec<&'a str>,
    algorithm: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    loaders: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    game_versions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version_types: Option<Vec<Channel>>,
}

impl Modrinth {
    pub(in crate::content::provider) fn new(http: Client) -> Self {
        Self { http }
    }

    async fn by_hash(
        &self,
        hashes: Vec<&str>,
    ) -> Result<HashMap<String, VersionWire>, ContentError> {
        if hashes.is_empty() {
            return Ok(HashMap::new());
        }
        self.post(
            "/version_files",
            &HashLookup {
                hashes,
                algorithm: ALGORITHM,
                loaders: None,
                game_versions: None,
                version_types: None,
            },
        )
        .await
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ContentError> {
        http::json(NAME, self.http.get(format!("{API}{path}")).query(query)).await
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T, ContentError> {
        http::json(NAME, self.http.post(format!("{API}{path}")).json(body)).await
    }

    fn project_type(kind: ContentKind) -> Result<&'static str, ContentError> {
        Ok(match kind {
            ContentKind::Mod => "mod",
            ContentKind::Plugin => "plugin",
            ContentKind::ResourcePack => "resourcepack",
            ContentKind::ShaderPack => "shader",
            ContentKind::DataPack => "datapack",
            ContentKind::Modpack => "modpack",
            ContentKind::World => {
                return Err(ContentError::Unsupported {
                    provider: NAME.to_owned(),
                    kind,
                });
            }
        })
    }

    fn facets(query: &SearchQuery) -> Result<Vec<Vec<String>>, ContentError> {
        let mut facets = vec![
            query
                .kinds
                .iter()
                .map(|kind| Ok(format!("project_type:{}", Self::project_type(*kind)?)))
                .collect::<Result<Vec<_>, ContentError>>()?,
        ];
        let loaders = Self::loader_facet(query);
        if !loaders.is_empty() {
            facets.push(
                loaders
                    .iter()
                    .map(|name| format!("categories:{name}"))
                    .collect(),
            );
        }
        let games = query.target.game_versions();
        if !games.is_empty() {
            facets.push(
                games
                    .iter()
                    .map(|game| format!("versions:{game}"))
                    .collect(),
            );
        }
        for group in query.categories.iter().filter(|group| !group.is_empty()) {
            facets.push(
                group
                    .iter()
                    .map(|category| format!("categories:{category}"))
                    .collect(),
            );
        }
        if let Some(environment) = query.environment {
            let side = match environment {
                Environment::Client => "client_side",
                Environment::Server => "server_side",
            };
            facets.push(vec![format!("{side}:required"), format!("{side}:optional")]);
        }
        Ok(facets)
    }

    fn loader_facet(query: &SearchQuery) -> Vec<&str> {
        if let [kind] = query.kinds.as_slice() {
            return filters_loader(*kind, &query.target)
                .unwrap_or_default()
                .iter()
                .map(String::as_str)
                .collect();
        }
        let mut names: Vec<&str> = query
            .target
            .loaders
            .iter()
            .flatten()
            .map(String::as_str)
            .collect();
        if names.is_empty() {
            return names;
        }
        if query.kinds.contains(&ContentKind::ResourcePack) {
            names.push("minecraft");
        }
        if query.kinds.contains(&ContentKind::ShaderPack) {
            names.extend(SHADER_LOADERS);
        }
        if query.kinds.contains(&ContentKind::DataPack) {
            names.push("datapack");
        }
        names
    }

    fn index(sort: Sort) -> &'static str {
        match sort {
            Sort::Relevance => "relevance",
            Sort::Downloads => "downloads",
            Sort::Follows => "follows",
            Sort::Newest => "newest",
            Sort::Updated => "updated",
        }
    }

    fn loaders(kind: ContentKind, target: &Target) -> Option<Vec<String>> {
        match kind {
            ContentKind::DataPack => Some(vec!["datapack".to_owned()]),
            ContentKind::ResourcePack => Some(vec!["minecraft".to_owned()]),
            _ => filters_loader(kind, target).map(<[String]>::to_vec),
        }
    }
}

#[async_trait]
impl Provider for Modrinth {
    fn id(&self) -> ProviderId {
        ProviderId::MODRINTH
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn kinds(&self) -> &'static [ContentKind] {
        &[
            ContentKind::Mod,
            ContentKind::Plugin,
            ContentKind::ResourcePack,
            ContentKind::ShaderPack,
            ContentKind::DataPack,
            ContentKind::Modpack,
        ]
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

    fn environment(&self) -> bool {
        true
    }

    async fn categories(&self, kind: ContentKind) -> Result<Vec<Category>, ContentError> {
        let project_type = match kind {
            ContentKind::DataPack | ContentKind::Plugin => "mod",
            _ => Self::project_type(kind)?,
        };
        let tags: Vec<CategoryWire> = self.get("/tag/category", &[]).await?;
        let mut categories: Vec<Category> = tags
            .into_iter()
            .filter(|tag| tag.project_type == project_type)
            .map(CategoryWire::category)
            .collect();
        categories.sort_by(|a, b| a.group.cmp(&b.group).then_with(|| a.name.cmp(&b.name)));
        Ok(categories)
    }

    async fn details(&self, project: &str) -> Result<ProjectDetails, ContentError> {
        let details: DetailsWire = self.get(&format!("/project/{project}"), &[]).await?;
        Ok(details.details())
    }

    async fn search(&self, query: &SearchQuery) -> Result<Paginated<Project>, ContentError> {
        let facets = Self::facets(query)?;
        let response: SearchResponse = self
            .get(
                "/search",
                &[
                    ("query", query.text.trim().to_owned()),
                    ("facets", serde_json::to_string(&facets).unwrap_or_default()),
                    ("index", Self::index(query.sort).to_owned()),
                    ("offset", query.page.offset().to_string()),
                    ("limit", query.page.size().to_string()),
                ],
            )
            .await?;
        Ok(Paginated::new(
            response
                .hits
                .into_iter()
                .map(|hit| hit.project(single(&query.kinds)))
                .collect(),
            query.page,
            response.total_hits,
        ))
    }

    async fn projects(&self, ids: &[String]) -> Result<Vec<Project>, ContentError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let projects: Vec<ProjectWire> = self
            .get(
                "/projects",
                &[("ids", serde_json::to_string(ids).unwrap_or_default())],
            )
            .await?;
        Ok(projects.into_iter().map(ProjectWire::project).collect())
    }

    async fn versions(
        &self,
        project: &str,
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<Version>, ContentError> {
        let mut query = Vec::new();
        if let Some(loaders) = Self::loaders(kind, target) {
            query.push((
                "loaders",
                serde_json::to_string(&loaders).unwrap_or_default(),
            ));
        }
        let games = target.game_versions();
        if !games.is_empty() {
            query.push((
                "game_versions",
                serde_json::to_string(&games).unwrap_or_default(),
            ));
        }
        let versions: Vec<VersionWire> = self
            .get(&format!("/project/{project}/version"), &query)
            .await?;
        Ok(versions
            .into_iter()
            .filter_map(VersionWire::version)
            .collect())
    }

    async fn version(&self, project: Option<&str>, id: &str) -> Result<Version, ContentError> {
        let path = match project {
            Some(project) => format!("/project/{project}/version/{id}"),
            None => format!("/version/{id}"),
        };
        let version: VersionWire = self.get(&path, &[]).await?;
        version
            .version()
            .ok_or_else(|| ContentError::NotFound(id.to_owned()))
    }

    fn hash(&self) -> HashKind {
        HashKind::Sha1
    }

    async fn identify(&self, hashes: &[String]) -> Result<Vec<(String, Version)>, ContentError> {
        let found = self
            .by_hash(hashes.iter().map(String::as_str).collect())
            .await?;
        Ok(found
            .into_iter()
            .filter_map(|(sha1, version)| {
                let version = version.version_for(&sha1)?;
                Some((sha1, version))
            })
            .collect())
    }

    async fn updates(
        &self,
        installed: &[(String, Source)],
        kind: ContentKind,
        target: &Target,
    ) -> Result<Vec<(String, Version)>, ContentError> {
        let hashes: Vec<&str> = installed.iter().map(|(sha1, _)| sha1.as_str()).collect();
        let current = self.by_hash(hashes.clone()).await?;
        let mut pending: Vec<(&str, Channel)> = hashes
            .into_iter()
            .map(|sha1| {
                let channel = current
                    .get(sha1)
                    .map_or(Channel::Release, |version| version.version_type);
                (sha1, channel)
            })
            .collect();
        let mut updates = Vec::new();
        for channel in Channel::Release.widening() {
            let hashes: Vec<&str> = pending
                .iter()
                .filter(|(_, installed)| *installed <= channel)
                .map(|(sha1, _)| *sha1)
                .collect();
            if hashes.is_empty() {
                continue;
            }
            let found: HashMap<String, VersionWire> = self
                .post(
                    "/version_files/update",
                    &HashLookup {
                        hashes,
                        algorithm: ALGORITHM,
                        loaders: Self::loaders(kind, target),
                        game_versions: Some(target.game_versions())
                            .filter(|games| !games.is_empty()),
                        version_types: Some(channel.accepted().collect()),
                    },
                )
                .await?;
            pending.retain(|(sha1, _)| !found.contains_key(*sha1));
            updates.extend(
                found
                    .into_iter()
                    .filter_map(|(sha1, version)| Some((sha1, version.version()?))),
            );
        }
        Ok(updates)
    }

    fn pack_index(&self) -> Option<&str> {
        Some(pack::INDEX)
    }

    fn read_pack(&self, index: &[u8], side: Side) -> Result<PackManifest, ContentError> {
        pack::read(index, side)
    }

    async fn client_only(&self, sha1: &[&str]) -> Result<HashSet<String>, ContentError> {
        let projects: Vec<(String, String)> = self
            .by_hash(sha1.to_vec())
            .await?
            .into_iter()
            .map(|(sha1, version)| (sha1, version.project_id))
            .collect();
        let ids: HashSet<&str> = projects.iter().map(|(_, id)| id.as_str()).collect();
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let sides: Vec<SideWire> = self
            .get(
                "/projects",
                &[("ids", serde_json::to_string(&ids).unwrap_or_default())],
            )
            .await?;
        let client_only: HashSet<String> = sides
            .into_iter()
            .filter(|project| project.server_side == UNSUPPORTED)
            .map(|project| project.id)
            .collect();
        Ok(projects
            .into_iter()
            .filter(|(_, id)| client_only.contains(id))
            .map(|(sha1, _)| sha1)
            .collect())
    }
}

fn single(kinds: &[ContentKind]) -> Option<ContentKind> {
    match kinds {
        [kind] => Some(*kind),
        _ => None,
    }
}
