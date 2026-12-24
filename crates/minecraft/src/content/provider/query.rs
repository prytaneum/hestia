use common::pagination::Page;
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use super::ProviderId;
use crate::content::ContentKind;
use crate::loader::LoaderKind;

const LEGACY_MAJOR: &str = "1";

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ContentTarget", optional_fields)]
pub struct Target {
    pub game_version: Option<String>,
    #[serde(default, deserialize_with = "accepted")]
    pub loaders: Option<Vec<String>>,
}

impl Target {
    pub fn new(game_version: String, loaders: &[&str]) -> Self {
        Self {
            game_version: Some(game_version),
            loaders: Some(owned(loaders)),
        }
    }

    pub fn accepting(game_version: Option<String>, loaders: Option<Vec<String>>) -> Self {
        Self {
            game_version,
            loaders: loaders.map(expanded),
        }
    }

    pub fn instance(game_version: String, loader: LoaderKind) -> Self {
        Self::new(game_version, compatible(loader))
    }

    pub(crate) fn game_versions(&self) -> Vec<String> {
        self.game_version
            .as_deref()
            .map(|game| hotfix_line(game).unwrap_or_else(|| vec![game.to_owned()]))
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Environment {
    Client,
    Server,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub provider: ProviderId,
    pub kinds: Vec<ContentKind>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub target: Target,
    #[serde(default)]
    pub sort: Sort,
    #[serde(default)]
    pub categories: Vec<Vec<String>>,
    #[serde(default)]
    pub environment: Option<Environment>,
    #[serde(default)]
    pub page: Page,
}

pub(crate) fn compatible(loader: LoaderKind) -> &'static [&'static str] {
    match loader {
        LoaderKind::Vanilla => &[],
        LoaderKind::Fabric => &["fabric"],
        LoaderKind::Quilt => &["quilt", "fabric"],
        LoaderKind::Forge => &["forge"],
        LoaderKind::NeoForge => &["neoforge"],
    }
}

pub(crate) fn filters_loader(kind: ContentKind, target: &Target) -> Option<&[String]> {
    match kind {
        ContentKind::Mod | ContentKind::Plugin | ContentKind::Modpack => target.loaders.as_deref(),
        _ => None,
    }
}

fn accepted<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<String>>, D::Error> {
    Ok(Option::<Vec<String>>::deserialize(deserializer)?.map(expanded))
}

fn expanded(loaders: Vec<String>) -> Vec<String> {
    let mut accepted = Vec::new();
    for loader in loaders {
        let names = loader
            .parse::<LoaderKind>()
            .map_or_else(|_| vec![loader], |kind| owned(compatible(kind)));
        for name in names {
            if !accepted.contains(&name) {
                accepted.push(name);
            }
        }
    }
    accepted
}

fn owned(loaders: &[&str]) -> Vec<String> {
    loaders.iter().map(|&loader| loader.to_owned()).collect()
}

fn hotfix_line(game: &str) -> Option<Vec<String>> {
    let mut parts = game.split('.');
    let (year, drop, hotfix) = (parts.next()?, parts.next()?, parts.next().unwrap_or("0"));
    if parts.next().is_some()
        || year == LEGACY_MAJOR
        || ![year, drop, hotfix].iter().all(|part| numeric(part))
    {
        return None;
    }
    let hotfix: u32 = hotfix.parse().ok()?;
    let base = format!("{year}.{drop}");
    let mut line = vec![game.to_owned()];
    if hotfix > 0 {
        line.push(base.clone());
        line.extend((1..hotfix).rev().map(|earlier| format!("{base}.{earlier}")));
    }
    Some(line)
}

fn numeric(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())
}
