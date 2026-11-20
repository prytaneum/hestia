//! Fills the Java roster through `hestia:game/java-provider`: `acme`, which
//! names its archives on `cdn.example.test`.

#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/game/wit"],
    inline: "package test:java; world guest { include hestia:game/java-plugin@0.1.0; import hestia:kernel/download@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::game::java_provider::{Guest, JavaPackage};
use crate::hestia::game::types::{Arch, Checksum, HashAlgorithm, JavaRelease, Os};
use crate::hestia::kernel::download;
use crate::hestia::kernel::types::PluginError;

struct Acme;

impl Guest for Acme {
    fn id() -> String {
        "acme".into()
    }

    fn releases() -> Result<Vec<JavaRelease>, PluginError> {
        if std::env::var_os("ACME_ONLINE").is_some() {
            download::fetch("https://cdn.example.test/releases.json", "releases.json", None)?;
        }
        Ok(vec![JavaRelease {
            major: 21,
            lts: true,
        }])
    }

    fn resolve(major: i32, os: Os, arch: Arch) -> Result<JavaPackage, PluginError> {
        if major != 21 {
            return Err(PluginError::NotFound(format!("java {major}")));
        }
        let os = match os {
            Os::Linux => "linux",
            Os::Windows => "windows",
            Os::Macos => "macos",
        };
        let arch = match arch {
            Arch::X64 => "x64",
            Arch::Aarch64 => "aarch64",
        };
        Ok(JavaPackage {
            vendor: "acme".into(),
            major,
            release_name: format!("acme-{major}-{os}-{arch}"),
            url: "https://cdn.example.test/jdk.zip".into(),
            archive_name: "jdk.zip".into(),
            checksum: Checksum {
                algorithm: HashAlgorithm::Sha256,
                hex: "0".repeat(64),
            },
            size: 0,
        })
    }
}

export!(Acme);
