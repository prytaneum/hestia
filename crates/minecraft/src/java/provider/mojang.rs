use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use common::download::Checksum;
use serde::Deserialize;

use crate::core::host::{Arch, Host, Os};
use crate::java::download::{Cache, FileEntry, FileTree, InstallPlan, LinkEntry};
use crate::java::provider::JavaProvider;
use crate::java::{JavaError, Release, RuntimeId, Vendor};

const INDEX_FILE: &str = "all.json";
const INDEX_TTL: Duration = Duration::from_secs(60 * 60);

pub(crate) struct Mojang {
    cache: Cache,
}

impl JavaProvider for Mojang {
    const VENDOR: Vendor = Vendor::Mojang;

    fn new(cache: Cache) -> Self {
        Self { cache }
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn releases(&self, host: Host, major: u32) -> Result<Vec<Release>, JavaError> {
        let mut releases: Vec<Release> = self
            .entries(host)
            .await?
            .into_iter()
            .map(|(release, _)| release)
            .filter(|release| release.major == major)
            .collect();
        releases.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
        tracing::debug!(count = releases.len(), "mojang releases resolved");
        Ok(releases)
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn plan(&self, host: Host, key: &str) -> Result<(Release, InstallPlan), JavaError> {
        let id = RuntimeId::managed(Self::VENDOR, key);
        let (release, entry) = self
            .entries(host)
            .await?
            .into_iter()
            .find(|(release, _)| release.id == id)
            .ok_or(JavaError::NotFound(id))?;

        let manifest: Manifest = self
            .cache
            .json(
                &entry.manifest.url,
                &format!("manifests/{}.json", entry.manifest.sha1),
                None,
            )
            .await?;
        tracing::debug!(files = manifest.len(), "mojang manifest loaded");
        Ok((release, manifest.into_plan()))
    }
}

impl Mojang {
    async fn entries(&self, host: Host) -> Result<Vec<(Release, IndexEntry)>, JavaError> {
        let Some(platform) = platform(host) else {
            tracing::debug!(?host, "mojang has no runtimes for this host");
            return Ok(Vec::new());
        };
        let mut index: Index = self
            .cache
            .json(INDEX_URL, INDEX_FILE, Some(INDEX_TTL))
            .await?;
        let Some(components) = index.remove(platform) else {
            return Ok(Vec::new());
        };

        Ok(components
            .into_iter()
            .filter(|(component, _)| is_runtime(component))
            .filter_map(|(component, entries)| {
                let entry = entries.into_iter().next()?;
                Some((release(&component, &entry)?, entry))
            })
            .collect())
    }
}

fn release(component: &str, entry: &IndexEntry) -> Option<Release> {
    Some(Release {
        id: RuntimeId::managed(Vendor::Mojang, component),
        vendor: Vendor::Mojang,
        major: major(&entry.version.name)?,
        version: entry.version.name.clone(),
        revision: entry.manifest.sha1.clone(),
    })
}

fn platform(host: Host) -> Option<&'static str> {
    match (host.os, host.arch) {
        (Os::Linux, Arch::X64) => Some("linux"),
        (Os::Linux, Arch::X86) => Some("linux-i386"),
        (Os::MacOs, Arch::X64) => Some("mac-os"),
        (Os::MacOs, Arch::Arm64) => Some("mac-os-arm64"),
        (Os::Windows, Arch::X64) => Some("windows-x64"),
        (Os::Windows, Arch::X86) => Some("windows-x86"),
        (Os::Windows, Arch::Arm64) => Some("windows-arm64"),
        (Os::Linux, Arch::Arm64) | (Os::MacOs, Arch::X86) => None,
    }
}

const INDEX_URL: &str = "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

type Index = HashMap<String, HashMap<String, Vec<IndexEntry>>>;

#[derive(Debug, Clone, Deserialize)]
struct IndexEntry {
    pub manifest: Resource,
    pub version: Version,
}

#[derive(Debug, Clone, Deserialize)]
struct Version {
    pub name: String,
}

fn is_runtime(component: &str) -> bool {
    component.starts_with("java-runtime-") || component.starts_with("jre-")
}

fn major(version: &str) -> Option<u32> {
    let version = version.strip_prefix("1.").unwrap_or(version);
    let end = version
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(version.len());
    version[..end].parse().ok()
}

#[derive(Debug, Clone, Deserialize)]
struct Resource {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    files: BTreeMap<String, ManifestEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum ManifestEntry {
    File {
        #[serde(default)]
        executable: bool,
        downloads: Downloads,
    },
    Directory,
    Link {
        target: String,
    },
}

#[derive(Debug, Deserialize)]
struct Downloads {
    raw: Resource,
}

impl Manifest {
    fn len(&self) -> usize {
        self.files.len()
    }

    fn into_plan(self) -> InstallPlan {
        let mut tree = FileTree::default();
        for (path, entry) in self.files {
            match entry {
                ManifestEntry::Directory => tree.directories.push(path),
                ManifestEntry::File {
                    executable,
                    downloads,
                } => tree.files.push(FileEntry {
                    path,
                    url: downloads.raw.url,
                    size: downloads.raw.size,
                    checksum: Checksum::Sha1(downloads.raw.sha1),
                    executable,
                }),
                ManifestEntry::Link { target } => tree.links.push(LinkEntry { path, target }),
            }
        }
        InstallPlan::Files(tree)
    }
}
