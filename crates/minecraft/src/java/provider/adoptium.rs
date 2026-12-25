use std::time::Duration;

use common::download::Checksum;
use serde::Deserialize;

use crate::core::host::{Arch, Host, Os};
use crate::java::download::Cache;
use crate::java::download::{Archive, ArchiveKind};
use crate::java::provider::{ArchiveProvider, ArchiveRelease};
use crate::java::{JavaError, Release, RuntimeId, Vendor};

const API: &str = "https://api.adoptium.net/v3/assets/latest";
const RELEASES: &str = "https://api.adoptium.net/v3/info/available_releases";
const TTL: Duration = Duration::from_secs(60 * 60);

pub(crate) struct Adoptium {
    cache: Cache,
}

impl Adoptium {
    pub(super) fn new(cache: Cache) -> Self {
        Self { cache }
    }

    pub(super) async fn majors(&self) -> Result<Vec<u32>, JavaError> {
        let releases: Releases = self
            .cache
            .json(RELEASES, "releases.json", Some(TTL))
            .await?;
        Ok(releases.available_lts_releases)
    }

    pub(super) async fn jdk(
        &self,
        host: Host,
        major: u32,
    ) -> Result<Option<ArchiveRelease>, JavaError> {
        self.package(host, major, "jdk", RuntimeId::jdk(major))
            .await
    }

    async fn package(
        &self,
        host: Host,
        major: u32,
        image: &str,
        id: RuntimeId,
    ) -> Result<Option<ArchiveRelease>, JavaError> {
        let (os, arch) = (api_os(host), api_arch(host));
        let url = format!(
            "{API}/{major}/hotspot?os={os}&architecture={arch}&image_type={image}&vendor=eclipse"
        );
        let assets: Vec<Asset> = self
            .cache
            .json(
                &url,
                &format!("assets/{image}-{major}-{os}-{arch}.json"),
                Some(TTL),
            )
            .await?;

        let found = assets
            .into_iter()
            .filter(|asset| asset.version.major == major)
            .find_map(|asset| archive_release(asset, id.clone()));
        tracing::debug!(
            os,
            arch,
            image,
            package = found.as_ref().map(|found| found.archive.url.as_str()),
            "adoptium release resolved"
        );
        Ok(found)
    }
}

impl ArchiveProvider for Adoptium {
    const VENDOR: Vendor = Vendor::Adoptium;

    #[tracing::instrument(level = "debug", skip(self))]
    async fn latest(&self, host: Host, major: u32) -> Result<Option<ArchiveRelease>, JavaError> {
        self.package(host, major, "jre", RuntimeId::managed(Self::VENDOR, major))
            .await
    }
}

fn archive_release(asset: Asset, id: RuntimeId) -> Option<ArchiveRelease> {
    let package = asset.binary.package;
    Some(ArchiveRelease {
        archive: Archive {
            kind: ArchiveKind::from_name(&package.name)?,
            url: package.link,
            size: Some(package.size),
            checksum: Checksum::Sha256(package.checksum),
        },
        release: Release {
            id,
            vendor: Vendor::Adoptium,
            major: asset.version.major,
            version: asset.version.openjdk_version,
            revision: asset.release_name,
        },
    })
}

#[derive(Debug, Clone, Deserialize)]
struct Releases {
    available_lts_releases: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
struct Asset {
    pub binary: Binary,
    pub release_name: String,
    pub version: Version,
}

#[derive(Debug, Clone, Deserialize)]
struct Binary {
    pub package: Package,
}

#[derive(Debug, Clone, Deserialize)]
struct Package {
    pub checksum: String,
    pub link: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
struct Version {
    pub major: u32,
    pub openjdk_version: String,
}

fn api_os(host: Host) -> &'static str {
    match host.os {
        Os::Linux => "linux",
        Os::Windows => "windows",
    }
}

fn api_arch(host: Host) -> &'static str {
    match host.arch {
        Arch::X64 => "x64",
        Arch::X86 => "x86",
        Arch::Arm64 => "aarch64",
    }
}
