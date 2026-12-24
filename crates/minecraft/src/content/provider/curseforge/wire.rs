use chrono::{DateTime, Utc};
use common::download::Checksum;
use serde::{Deserialize, Deserializer};

use crate::content::ContentKind;
use crate::content::provider::{
    BodyFormat, Category, Channel, Dependency, Project, ProjectDetails, ProviderId, Version,
    VersionFile,
};

pub(super) const BUKKIT: &str = "bukkit";
const LOADERS: [(&str, u8); 4] = [("forge", 1), ("fabric", 4), ("quilt", 5), ("neoforge", 6)];
const CLIENT: &str = "Client";
const SERVER: &str = "Server";
const BUKKIT_VERSIONS: u32 = 1;
const REQUIRED: u8 = 3;
const SHA1: u8 = 1;

#[derive(Debug, Deserialize)]
pub(super) struct Data<T> {
    pub data: T,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SearchResponse {
    pub data: Vec<ModWire>,
    pub pagination: Pagination,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Pagination {
    pub total_count: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ModWire {
    pub id: u64,
    name: String,
    #[serde(default)]
    summary: String,
    #[serde(deserialize_with = "count")]
    download_count: u64,
    logo: Option<Logo>,
    #[serde(default)]
    authors: Vec<Author>,
    links: Option<Links>,
    #[serde(default)]
    pub latest_files_indexes: Vec<FileIndex>,
    pub class_id: Option<u32>,
    #[serde(default)]
    categories: Vec<CategoryName>,
    date_modified: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct CategoryName {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Logo {
    thumbnail_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Author {
    name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Links {
    website_url: Option<String>,
    wiki_url: Option<String>,
    issues_url: Option<String>,
    source_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FileIndex {
    pub game_version: String,
    pub file_id: u64,
    pub release_type: u8,
    mod_loader: Option<u8>,
    game_version_type_id: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FileWire {
    pub id: u64,
    pub mod_id: u64,
    display_name: String,
    file_name: String,
    release_type: u8,
    file_date: DateTime<Utc>,
    file_length: u64,
    download_url: Option<String>,
    #[serde(default)]
    hashes: Vec<HashWire>,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    dependencies: Vec<DependencyWire>,
    pub file_fingerprint: u64,
    #[serde(default)]
    server_pack_file_id: Option<u64>,
    #[serde(default)]
    sortable_game_versions: Vec<SortableVersion>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SortableVersion {
    game_version_type_id: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct HashWire {
    value: String,
    algo: u8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DependencyWire {
    mod_id: u64,
    relation_type: u8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CategoryWire {
    pub id: u64,
    pub name: String,
    pub parent_category_id: Option<u64>,
    pub is_class: Option<bool>,
}

impl CategoryWire {
    pub(super) fn category(self, group: Option<String>) -> Category {
        Category {
            id: self.id.to_string(),
            name: self.name,
            group,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Fingerprints {
    #[serde(default)]
    pub exact_matches: Vec<Match>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Match {
    pub file: FileWire,
}

impl ModWire {
    pub(super) fn details(self, body: String) -> ProjectDetails {
        let links = self.links.unwrap_or_default();
        ProjectDetails {
            body,
            format: BodyFormat::Html,
            source_url: links.source_url.filter(|url| !url.is_empty()),
            issues_url: links.issues_url.filter(|url| !url.is_empty()),
            wiki_url: links.wiki_url.filter(|url| !url.is_empty()),
            discord_url: None,
            categories: self
                .categories
                .into_iter()
                .map(|category| category.name)
                .collect(),
            followers: None,
            updated: self.date_modified,
            license: None,
        }
    }

    pub(super) fn project(self) -> Project {
        Project {
            provider: ProviderId::CURSEFORGE,
            kind: self
                .class_id
                .and_then(super::provider::kind_of)
                .unwrap_or(ContentKind::Mod),
            url: self
                .links
                .and_then(|links| links.website_url)
                .unwrap_or_else(|| format!("https://www.curseforge.com/projects/{}", self.id)),
            id: self.id.to_string(),
            reference: self.id.to_string(),
            title: self.name,
            summary: self.summary,
            author: self.authors.into_iter().next().map(|author| author.name),
            icon_url: self.logo.and_then(|logo| logo.thumbnail_url),
            downloads: self.download_count,
        }
    }
}

impl FileIndex {
    pub(super) fn loader(&self) -> Option<&'static str> {
        if self.game_version_type_id == Some(BUKKIT_VERSIONS) {
            return Some(BUKKIT);
        }
        self.mod_loader.and_then(loader_name)
    }
}

impl FileWire {
    pub(super) fn server_pack(&self) -> Option<u64> {
        self.server_pack_file_id.filter(|id| *id != 0)
    }

    pub(super) fn client_only(&self) -> bool {
        let tagged = |side: &str| self.game_versions.iter().any(|tag| tag == side);
        tagged(CLIENT) && !tagged(SERVER)
    }

    pub(super) fn version(self) -> Version {
        let bukkit = self
            .sortable_game_versions
            .iter()
            .any(|version| version.game_version_type_id == Some(BUKKIT_VERSIONS));
        let (mut loaders, game_versions): (Vec<String>, Vec<String>) = self
            .game_versions
            .into_iter()
            .map(|tag| tag.to_lowercase())
            .filter(|tag| is_loader(tag) || tag.starts_with(|c: char| c.is_ascii_digit()))
            .partition(|tag| is_loader(tag));
        if bukkit {
            loaders.push(BUKKIT.to_owned());
        }
        Version {
            provider: ProviderId::CURSEFORGE,
            project_id: self.mod_id.to_string(),
            id: self.id.to_string(),
            number: self.display_name,
            channel: channel(self.release_type),
            published: self.file_date,
            game_versions,
            loaders,
            file: VersionFile {
                name: self.file_name,
                url: self.download_url,
                size: self.file_length,
                checksum: self
                    .hashes
                    .into_iter()
                    .find(|hash| hash.algo == SHA1)
                    .map(|hash| hash.value)
                    .map(Checksum::Sha1),
            },
            server_pack: None,
            dependencies: self
                .dependencies
                .into_iter()
                .filter(|dependency| dependency.relation_type == REQUIRED)
                .map(|dependency| Dependency {
                    project_id: Some(dependency.mod_id.to_string()),
                    version_id: None,
                    name: None,
                })
                .collect(),
        }
    }
}

pub(super) fn loader_code(name: &str) -> Option<u8> {
    LOADERS
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, code)| *code)
}

fn loader_name(code: u8) -> Option<&'static str> {
    LOADERS
        .iter()
        .find(|(_, candidate)| *candidate == code)
        .map(|(name, _)| *name)
}

fn is_loader(tag: &str) -> bool {
    loader_code(tag).is_some()
}

pub(super) fn channel(release_type: u8) -> Channel {
    match release_type {
        2 => Channel::Beta,
        3 => Channel::Alpha,
        _ => Channel::Release,
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "download counts are non-negative whole numbers"
)]
fn count<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    Ok(f64::deserialize(deserializer)?.max(0.0) as u64)
}
