use chrono::{DateTime, Utc};
use common::download::Checksum;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ProviderId;
use crate::content::ContentKind;

const CHANNELS: [Channel; 3] = [Channel::Release, Channel::Beta, Channel::Alpha];

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub provider: ProviderId,
    pub kind: ContentKind,
    pub id: String,
    pub reference: String,
    pub title: String,
    pub summary: String,
    pub author: Option<String>,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub url: String,
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BodyFormat {
    Markdown,
    Html,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetails {
    pub body: String,
    pub format: BodyFormat,
    pub source_url: Option<String>,
    pub issues_url: Option<String>,
    pub wiki_url: Option<String>,
    pub discord_url: Option<String>,
    pub categories: Vec<String>,
    pub followers: Option<u64>,
    pub updated: Option<DateTime<Utc>>,
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub name: String,
    pub group: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Release,
    Beta,
    Alpha,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ProjectVersion")]
pub struct Version {
    pub provider: ProviderId,
    pub project_id: String,
    pub id: String,
    pub number: String,
    pub channel: Channel,
    pub published: DateTime<Utc>,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub file: VersionFile,
    pub server_pack: Option<VersionFile>,
    #[serde(skip)]
    pub dependencies: Vec<Dependency>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionFile {
    pub name: String,
    pub url: Option<String>,
    pub size: u64,
    #[serde(skip)]
    pub checksum: Option<Checksum>,
}

#[derive(Debug, Clone)]
pub struct Dependency {
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub name: Option<String>,
}

impl VersionFile {
    pub(crate) fn sha1(&self) -> Option<&str> {
        match &self.checksum {
            Some(Checksum::Sha1(sha1)) => Some(sha1),
            _ => None,
        }
    }
}

impl Channel {
    pub(crate) fn widening(self) -> impl Iterator<Item = Self> {
        CHANNELS.into_iter().filter(move |channel| *channel >= self)
    }

    pub(crate) fn accepted(self) -> impl Iterator<Item = Self> {
        CHANNELS.into_iter().filter(move |channel| *channel <= self)
    }
}

pub(crate) fn newest(mut versions: Vec<Version>, channel: Channel) -> Option<Version> {
    versions.sort_by_key(|version| std::cmp::Reverse(version.published));
    let channel = channel
        .widening()
        .find(|allowed| versions.iter().any(|version| version.channel <= *allowed))?;
    versions
        .into_iter()
        .find(|version| version.channel <= channel)
}

pub(crate) fn label(name: &str) -> String {
    let label = name.replace(['-', '_'], " ");
    let mut chars = label.trim().chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
