use std::time::Duration;

use common::download::Checksum;
use serde::Deserialize;

use crate::core::host::{Arch, Host, Os};
use crate::java::download::Cache;
use crate::java::download::{Archive, ArchiveKind};
use crate::java::provider::{ArchiveProvider, ArchiveRelease};
use crate::java::{JavaError, Release, RuntimeId, Vendor};

const API: &str = "https://api.azul.com/metadata/v1/zulu/packages/";
const FILTERS: &str = "java_package_type=jre&javafx_bundled=false&crac_supported=false&latest=true&release_status=ga&availability_types=CA&certifications=tck&page=1&page_size=100&include_fields=sha256_hash,hw_bitness,lib_c_type";
const TTL: Duration = Duration::from_secs(60 * 60);

pub(crate) struct Zulu {
    cache: Cache,
}

impl ArchiveProvider for Zulu {
    const VENDOR: Vendor = Vendor::Zulu;

    fn new(cache: Cache) -> Self {
        Self { cache }
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn latest(&self, host: Host, major: u32) -> Result<Option<ArchiveRelease>, JavaError> {
        let (os, arch, bitness) = (api_os(host), api_arch(host), api_bitness(host));
        let url = format!(
            "{API}?java_version={major}&os={os}&arch={arch}&archive_type={}&{FILTERS}",
            api_archive_type(host)
        );
        let packages: Vec<Package> = self
            .cache
            .json(
                &url,
                &format!("packages/{major}-{os}-{arch}.json"),
                Some(TTL),
            )
            .await?;

        let found = packages
            .into_iter()
            .filter(|package| {
                package.java_version.first() == Some(&major)
                    && package.hw_bitness == Some(bitness)
                    && package
                        .lib_c_type
                        .as_deref()
                        .is_none_or(|libc| libc == "glibc")
            })
            .max_by(|a, b| {
                (&a.java_version, &a.distro_version).cmp(&(&b.java_version, &b.distro_version))
            })
            .and_then(|package| archive_release(package, major));
        tracing::debug!(
            os,
            arch,
            bitness,
            package = found.as_ref().map(|found| found.archive.url.as_str()),
            "zulu release resolved"
        );
        Ok(found)
    }
}

fn archive_release(package: Package, major: u32) -> Option<ArchiveRelease> {
    let version = package.version();
    Some(ArchiveRelease {
        archive: Archive {
            kind: ArchiveKind::from_name(&package.name)?,
            checksum: Checksum::Sha256(package.sha256_hash?),
            url: package.download_url,
            size: None,
        },
        release: Release {
            id: RuntimeId::managed(Vendor::Zulu, major),
            vendor: Vendor::Zulu,
            major,
            version,
            revision: package.package_uuid,
        },
    })
}

#[derive(Debug, Clone, Deserialize)]
struct Package {
    pub download_url: String,
    pub name: String,
    pub package_uuid: String,
    pub java_version: Vec<u32>,
    pub distro_version: Vec<u32>,
    pub sha256_hash: Option<String>,
    pub hw_bitness: Option<u32>,
    pub lib_c_type: Option<String>,
}

impl Package {
    pub(super) fn version(&self) -> String {
        self.java_version
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }
}

fn api_os(host: Host) -> &'static str {
    match host.os {
        Os::Linux => "linux-glibc",
        Os::MacOs => "macos",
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

fn api_bitness(host: Host) -> u32 {
    match host.arch {
        Arch::X64 | Arch::Arm64 => 64,
        Arch::X86 => 32,
    }
}

fn api_archive_type(host: Host) -> &'static str {
    match host.os {
        Os::Windows => "zip",
        Os::Linux | Os::MacOs => "tar.gz",
    }
}
