use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Rule;

const MOJANG_LIBRARIES: &str = "https://libraries.minecraft.net/";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Library {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natives: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extract: Option<Extract>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<Rule>>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub include_in_classpath: bool,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub downloadable: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct LibraryDownloads {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact: Option<Artifact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classifiers: Option<BTreeMap<String, Artifact>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Artifact {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Extract {
    #[serde(default)]
    pub exclude: Vec<String>,
}

struct Coordinates<'a> {
    group: &'a str,
    artifact: &'a str,
    version: &'a str,
    classifier: Option<&'a str>,
    extension: &'a str,
}

impl Library {
    pub(crate) fn key(&self) -> Option<(&str, &str, Option<&str>)> {
        let coordinates = self.coordinates()?;
        Some((
            coordinates.group,
            coordinates.artifact,
            coordinates.classifier,
        ))
    }

    pub(crate) fn natives_classifier(&self, os: &str, bits: &str) -> Option<String> {
        self.natives
            .as_ref()?
            .get(os)
            .map(|classifier| classifier.replace("${arch}", bits))
    }

    pub(crate) fn artifact(&self) -> Option<Artifact> {
        if let Some(artifact) = self
            .downloads
            .as_ref()
            .and_then(|downloads| downloads.artifact.clone())
        {
            return Some(Artifact {
                path: artifact.path.or_else(|| self.maven_path(None)),
                ..artifact
            });
        }
        if self.downloads.is_some() || self.natives.is_some() {
            return None;
        }
        let path = self.maven_path(None)?;
        let base = self.url.as_deref().unwrap_or(MOJANG_LIBRARIES);
        let separator = if base.ends_with('/') { "" } else { "/" };
        Some(Artifact {
            url: format!("{base}{separator}{path}"),
            path: Some(path),
            sha1: None,
            size: None,
        })
    }

    pub(crate) fn classifier(&self, classifier: &str) -> Option<Artifact> {
        let artifact = self
            .downloads
            .as_ref()?
            .classifiers
            .as_ref()?
            .get(classifier)?
            .clone();
        Some(Artifact {
            path: artifact.path.or_else(|| self.maven_path(Some(classifier))),
            ..artifact
        })
    }

    fn maven_path(&self, classifier: Option<&str>) -> Option<String> {
        let coordinates = self.coordinates()?;
        let classifier = classifier.or(coordinates.classifier);
        let file = match classifier {
            Some(classifier) => format!(
                "{}-{}-{classifier}.{}",
                coordinates.artifact, coordinates.version, coordinates.extension
            ),
            None => format!(
                "{}-{}.{}",
                coordinates.artifact, coordinates.version, coordinates.extension
            ),
        };
        Some(format!(
            "{}/{}/{}/{file}",
            coordinates.group.replace('.', "/"),
            coordinates.artifact,
            coordinates.version
        ))
    }

    fn coordinates(&self) -> Option<Coordinates<'_>> {
        let (name, extension) = self.name.split_once('@').unwrap_or((&self.name, "jar"));
        let mut parts = name.split(':');
        let group = parts.next()?;
        let artifact = parts.next()?;
        let version = parts.next()?;
        let classifier = parts.next();
        if parts.next().is_some() {
            return None;
        }
        Some(Coordinates {
            group,
            artifact,
            version,
            classifier,
            extension,
        })
    }
}

fn enabled() -> bool {
    true
}

#[expect(clippy::trivially_copy_pass_by_ref)]
fn is_enabled(value: &bool) -> bool {
    *value
}
