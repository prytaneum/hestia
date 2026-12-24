use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::content::ContentKind;
use crate::content::provider::{
    BodyFormat, Category, Channel, Dependency, Project, ProjectDetails, ProviderId, Version,
    VersionFile,
};

const SITE: &str = "https://modrinth.com";

fn label(name: &str) -> String {
    let label = name.replace('-', " ");
    let mut chars = label.trim().chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn kind_of(project_type: &str) -> ContentKind {
    match project_type {
        "resourcepack" => ContentKind::ResourcePack,
        "shader" => ContentKind::ShaderPack,
        "datapack" => ContentKind::DataPack,
        "modpack" => ContentKind::Modpack,
        _ => ContentKind::Mod,
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct SearchResponse {
    pub hits: Vec<Hit>,
    pub total_hits: u64,
}

#[derive(Debug, Deserialize)]
pub(super) struct Hit {
    project_id: String,
    slug: Option<String>,
    title: String,
    description: String,
    author: String,
    icon_url: Option<String>,
    downloads: u64,
    project_type: String,
}

impl Hit {
    pub(super) fn project(self, kind: Option<ContentKind>) -> Project {
        let slug = self.slug.unwrap_or_else(|| self.project_id.clone());
        Project {
            provider: ProviderId::MODRINTH,
            kind: kind.unwrap_or_else(|| kind_of(&self.project_type)),
            url: format!("{SITE}/{}/{slug}", self.project_type),
            id: self.project_id,
            slug,
            title: self.title,
            summary: self.description,
            author: Some(self.author),
            icon_url: self.icon_url.filter(|url| !url.is_empty()),
            downloads: self.downloads,
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct ProjectWire {
    id: String,
    slug: Option<String>,
    title: String,
    description: String,
    icon_url: Option<String>,
    downloads: u64,
    project_type: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct SideWire {
    pub id: String,
    pub server_side: String,
}

impl ProjectWire {
    pub(super) fn project(self) -> Project {
        let slug = self.slug.unwrap_or_else(|| self.id.clone());
        Project {
            provider: ProviderId::MODRINTH,
            kind: kind_of(&self.project_type),
            url: format!("{SITE}/{}/{slug}", self.project_type),
            id: self.id,
            slug,
            title: self.title,
            summary: self.description,
            author: None,
            icon_url: self.icon_url.filter(|url| !url.is_empty()),
            downloads: self.downloads,
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct VersionWire {
    id: String,
    pub project_id: String,
    version_number: String,
    version_type: String,
    date_published: DateTime<Utc>,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    files: Vec<FileWire>,
    #[serde(default)]
    dependencies: Vec<DependencyWire>,
}

#[derive(Debug, Deserialize)]
struct FileWire {
    url: String,
    filename: String,
    size: u64,
    #[serde(default)]
    primary: bool,
    hashes: HashesWire,
}

#[derive(Debug, Deserialize)]
struct HashesWire {
    sha1: Option<String>,
    sha512: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DependencyWire {
    project_id: Option<String>,
    version_id: Option<String>,
    dependency_type: String,
}

impl VersionWire {
    pub(super) fn version(self) -> Option<Version> {
        let index = self.files.iter().position(|file| file.primary).unwrap_or(0);
        self.with_file(index)
    }

    pub(super) fn version_for(self, sha1: &str) -> Option<Version> {
        let index = self
            .files
            .iter()
            .position(|file| file.hashes.sha1.as_deref() == Some(sha1))
            .or_else(|| self.files.iter().position(|file| file.primary))
            .unwrap_or(0);
        self.with_file(index)
    }

    fn with_file(mut self, index: usize) -> Option<Version> {
        if index >= self.files.len() {
            return None;
        }
        let file = self.files.swap_remove(index);
        Some(Version {
            provider: ProviderId::MODRINTH,
            project_id: self.project_id,
            id: self.id,
            number: self.version_number,
            channel: match self.version_type.as_str() {
                "beta" => Channel::Beta,
                "alpha" => Channel::Alpha,
                _ => Channel::Release,
            },
            published: self.date_published,
            game_versions: self.game_versions,
            loaders: self.loaders,
            file: VersionFile {
                name: file.filename,
                url: Some(file.url),
                size: file.size,
                sha1: file.hashes.sha1,
                sha512: file.hashes.sha512,
            },
            server_pack: None,
            dependencies: self
                .dependencies
                .into_iter()
                .filter(|dependency| dependency.dependency_type == "required")
                .filter(|dependency| {
                    dependency.project_id.is_some() || dependency.version_id.is_some()
                })
                .map(|dependency| Dependency {
                    project_id: dependency.project_id,
                    version_id: dependency.version_id,
                })
                .collect(),
        })
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct CategoryWire {
    name: String,
    pub project_type: String,
    header: String,
}

impl CategoryWire {
    pub(super) fn category(self) -> Category {
        Category {
            name: label(&self.name),
            id: self.name,
            group: Some(self.header),
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct DetailsWire {
    #[serde(default)]
    body: String,
    issues_url: Option<String>,
    source_url: Option<String>,
    wiki_url: Option<String>,
    discord_url: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    followers: u64,
    updated: Option<DateTime<Utc>>,
    license: Option<LicenseWire>,
}

#[derive(Debug, Deserialize)]
struct LicenseWire {
    id: String,
    #[serde(default)]
    name: String,
}

impl DetailsWire {
    pub(super) fn details(self) -> ProjectDetails {
        ProjectDetails {
            body: self.body,
            format: BodyFormat::Markdown,
            source_url: self.source_url,
            issues_url: self.issues_url,
            wiki_url: self.wiki_url,
            discord_url: self.discord_url,
            categories: self.categories.iter().map(|name| label(name)).collect(),
            followers: Some(self.followers),
            updated: self.updated,
            license: self.license.map(|license| {
                if license.name.is_empty() {
                    license.id
                } else {
                    license.name
                }
            }),
        }
    }
}
