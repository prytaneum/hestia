//! A Java distribution a WASM plugin offers through `java-provider`, as the
//! engine's [`JavaProvider`]. The archive it names is downloaded by `Java`
//! under the hosts the user granted the plugin, and must carry a checksum.

use anyhow::{bail, Result};
use async_trait::async_trait;
use kernel::game::{Arch, Os};
use kernel::Provider;
use proto::error::ErrorInfo;
use proto::java::JavaRelease;

use crate::java::{JavaPackage, JavaProvider, JavaTarget};

pub(super) struct Hosted {
    provider: Provider,
    id: String,
}

impl Hosted {
    pub(super) fn new(provider: Provider, local: &str) -> Self {
        let id = format!("{}.{local}", provider.plugin());
        Hosted { provider, id }
    }
}

fn host(target: &JavaTarget) -> Result<(Os, Arch)> {
    let os = match target.os.as_str() {
        "linux" => Os::Linux,
        "windows" => Os::Windows,
        "mac" => Os::Macos,
        other => bail!("no Java builds for the operating system '{other}'"),
    };
    let arch = match target.arch.as_str() {
        "x64" => Arch::X64,
        "aarch64" => Arch::Aarch64,
        other => bail!("no Java builds for the architecture '{other}'"),
    };
    Ok((os, arch))
}

#[async_trait]
impl JavaProvider for Hosted {
    fn id(&self) -> &str {
        &self.id
    }

    async fn releases(&self) -> Result<Vec<JavaRelease>> {
        Ok(self
            .provider
            .java_releases()
            .await
            .map_err(ErrorInfo::from)?)
    }

    async fn resolve(&self, major: i32, target: &JavaTarget) -> Result<JavaPackage> {
        let (os, arch) = host(target)?;
        let package = self
            .provider
            .java_resolve(major, os, arch)
            .await
            .map_err(ErrorInfo::from)?;
        Ok(JavaPackage {
            vendor: package.vendor,
            major: package.major,
            release_name: package.release_name,
            url: package.url,
            archive_name: package.archive_name,
            checksum: package.checksum,
            size: package.size,
            policy: self.provider.policy(),
        })
    }
}
