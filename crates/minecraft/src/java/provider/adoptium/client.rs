use std::time::Duration;

use common::download::Checksum;

use super::asset::Asset;
use super::platform;
use crate::host::Host;
use crate::java::catalog::Cache;
use crate::java::install::{Archive, ArchiveKind};
use crate::java::provider::{ArchiveProvider, ArchiveRelease};
use crate::java::{JavaError, Release, RuntimeId, Vendor};

const API: &str = "https://api.adoptium.net/v3/assets/latest";
const TTL: Duration = Duration::from_secs(60 * 60);

pub(crate) struct Adoptium {
    cache: Cache,
}

impl ArchiveProvider for Adoptium {
    const VENDOR: Vendor = Vendor::Adoptium;

    fn new(cache: Cache) -> Self {
        Self { cache }
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn latest(&self, host: Host, major: u32) -> Result<Option<ArchiveRelease>, JavaError> {
        let (os, arch) = (platform::os(host), platform::arch(host));
        let url = format!(
            "{API}/{major}/hotspot?os={os}&architecture={arch}&image_type=jre&vendor=eclipse"
        );
        let assets: Vec<Asset> = self
            .cache
            .json(&url, &format!("assets/{major}-{os}-{arch}.json"), Some(TTL))
            .await?;

        let found = assets
            .into_iter()
            .filter(|asset| asset.version.major == major)
            .find_map(archive_release);
        tracing::debug!(
            os,
            arch,
            package = found.as_ref().map(|found| found.archive.url.as_str()),
            "adoptium release resolved"
        );
        Ok(found)
    }
}

fn archive_release(asset: Asset) -> Option<ArchiveRelease> {
    let package = asset.binary.package;
    Some(ArchiveRelease {
        archive: Archive {
            kind: ArchiveKind::from_name(&package.name)?,
            url: package.link,
            size: Some(package.size),
            checksum: Checksum::Sha256(package.checksum),
        },
        release: Release {
            id: RuntimeId::managed(Vendor::Adoptium, asset.version.major),
            vendor: Vendor::Adoptium,
            major: asset.version.major,
            version: asset.version.openjdk_version,
            revision: asset.release_name,
        },
    })
}
