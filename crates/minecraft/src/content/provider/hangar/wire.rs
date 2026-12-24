use std::collections::HashMap;

use chrono::{DateTime, Utc};
use common::download::Checksum;
use serde::Deserialize;

use crate::content::ContentKind;
use crate::content::provider::{
    BodyFormat, Channel, Dependency, Project, ProjectDetails, ProviderId, Version, VersionFile,
    label,
};

const SITE: &str = "https://hangar.papermc.io";
const DISCORD: &str = "discord";
const ALPHA: &str = "alpha";
const DEFAULT_CHANNEL: &str = "FROZEN";

pub(super) const PLATFORM: &str = "PAPER";
pub(super) const FOLIA_TAG: &str = "SUPPORTS_FOLIA";
pub(super) const PAPER: &str = "paper";
pub(super) const FOLIA: &str = "folia";

#[derive(Debug, Deserialize)]
pub(super) struct Page<T> {
    pub pagination: Pagination,
    pub result: Vec<T>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Pagination {
    pub count: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProjectWire {
    pub id: u64,
    name: String,
    namespace: Namespace,
    stats: Stats,
    category: String,
    description: Option<String>,
    last_updated: Option<DateTime<Utc>>,
    settings: Settings,
    avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Namespace {
    owner: String,
    slug: String,
}

#[derive(Debug, Deserialize)]
struct Stats {
    downloads: u64,
    stars: u64,
}

#[derive(Debug, Deserialize)]
struct Settings {
    #[serde(default)]
    links: Vec<LinkGroup>,
    #[serde(default)]
    tags: Vec<String>,
    license: Option<License>,
}

#[derive(Debug, Deserialize)]
struct LinkGroup {
    #[serde(default)]
    links: Vec<Link>,
}

#[derive(Debug, Deserialize)]
struct Link {
    name: String,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct License {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct VersionWire {
    id: u64,
    project_id: u64,
    name: String,
    created_at: DateTime<Utc>,
    channel: ChannelWire,
    downloads: HashMap<String, Download>,
    #[serde(default)]
    plugin_dependencies: HashMap<String, Vec<DependencyWire>>,
    #[serde(default)]
    platform_dependencies: HashMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct ChannelWire {
    name: String,
    #[serde(default)]
    flags: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Download {
    file_info: Option<FileInfo>,
    download_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileInfo {
    name: String,
    size_bytes: u64,
    sha256_hash: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DependencyWire {
    name: String,
    project_id: Option<u64>,
    required: bool,
}

impl ProjectWire {
    pub(super) fn supports_folia(&self) -> bool {
        self.settings.tags.iter().any(|tag| tag == FOLIA_TAG)
    }

    pub(super) fn project(self) -> Project {
        Project {
            provider: ProviderId::HANGAR,
            kind: ContentKind::Plugin,
            id: self.id.to_string(),
            url: format!("{SITE}/{}/{}", self.namespace.owner, self.namespace.slug),
            reference: self.namespace.slug,
            title: self.name,
            summary: self.description.unwrap_or_default(),
            author: Some(self.namespace.owner),
            icon_url: self.avatar_url,
            downloads: self.stats.downloads,
        }
    }

    pub(super) fn details(self, body: String) -> ProjectDetails {
        let link = |wanted: &dyn Fn(&str, &str) -> bool| {
            self.settings
                .links
                .iter()
                .flat_map(|group| &group.links)
                .filter_map(|link| Some((link.name.to_lowercase(), link.url.clone()?)))
                .find(|(name, url)| wanted(name, url))
                .map(|(_, url)| url)
        };
        ProjectDetails {
            source_url: link(&|name, _| name.starts_with("source")),
            issues_url: link(&|name, _| name.starts_with("issue")),
            wiki_url: link(&|name, _| name.starts_with("wiki")),
            discord_url: link(&|_, url| url.contains(DISCORD)),
            body,
            format: BodyFormat::Markdown,
            categories: vec![label(&self.category)],
            followers: Some(self.stats.stars),
            updated: self.last_updated,
            license: self.settings.license.and_then(|license| license.name),
        }
    }
}

impl VersionWire {
    pub(super) fn has_file(&self, sha256: &str) -> bool {
        self.downloads
            .get(PLATFORM)
            .and_then(|download| download.file_info.as_ref())
            .is_some_and(|file| file.sha256_hash.eq_ignore_ascii_case(sha256))
    }

    pub(super) fn version(mut self, folia: bool) -> Option<Version> {
        let download = self.downloads.remove(PLATFORM)?;
        let file = match download.file_info {
            Some(file) => VersionFile {
                name: file.name,
                url: download.download_url,
                size: file.size_bytes,
                checksum: Some(Checksum::Sha256(file.sha256_hash)),
            },
            None => VersionFile {
                name: format!("{}.jar", self.name),
                url: None,
                size: 0,
                checksum: None,
            },
        };
        let mut loaders = vec![PAPER.to_owned()];
        if folia {
            loaders.push(FOLIA.to_owned());
        }
        Some(Version {
            provider: ProviderId::HANGAR,
            project_id: self.project_id.to_string(),
            id: self.id.to_string(),
            number: self.name,
            channel: self.channel.channel(),
            published: self.created_at,
            game_versions: self
                .platform_dependencies
                .remove(PLATFORM)
                .unwrap_or_default(),
            loaders,
            file,
            server_pack: None,
            dependencies: self
                .plugin_dependencies
                .remove(PLATFORM)
                .unwrap_or_default()
                .into_iter()
                .filter(|dependency| dependency.required)
                .map(|dependency| Dependency {
                    project_id: dependency.project_id.map(|id| id.to_string()),
                    version_id: None,
                    name: Some(dependency.name),
                })
                .collect(),
        })
    }
}

impl ChannelWire {
    fn channel(&self) -> Channel {
        if self.flags.iter().any(|flag| flag == DEFAULT_CHANNEL) {
            Channel::Release
        } else if self.name.eq_ignore_ascii_case(ALPHA) {
            Channel::Alpha
        } else {
            Channel::Beta
        }
    }
}
