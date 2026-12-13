use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;

use crate::host::Arch;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbeReport {
    pub version: String,
    pub major: u32,
    pub vendor: String,
    pub arch: Arch,
    pub home: PathBuf,
}

impl ProbeReport {
    pub(super) fn parse(stdout: &str) -> Result<Self, String> {
        let values: HashMap<&str, &str> = stdout
            .lines()
            .filter_map(|line| line.trim_end_matches('\r').split_once('='))
            .collect();
        let get = |key: &str| {
            values
                .get(key)
                .copied()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| format!("missing {key}"))
        };

        let specification = get("java.specification.version")?;
        let os_arch = get("os.arch")?;
        Ok(Self {
            version: get("java.version")?.to_owned(),
            major: major(specification)
                .ok_or_else(|| format!("unrecognised specification version {specification}"))?,
            vendor: get("java.vendor")?.to_owned(),
            arch: arch(os_arch).ok_or_else(|| format!("unsupported architecture {os_arch}"))?,
            home: PathBuf::from(get("java.home")?),
        })
    }
}

fn major(specification: &str) -> Option<u32> {
    specification
        .strip_prefix("1.")
        .unwrap_or(specification)
        .parse()
        .ok()
}

fn arch(os_arch: &str) -> Option<Arch> {
    match os_arch {
        "amd64" | "x86_64" => Some(Arch::X64),
        "x86" | "i386" | "i486" | "i586" | "i686" => Some(Arch::X86),
        "aarch64" | "arm64" => Some(Arch::Arm64),
        _ => None,
    }
}
