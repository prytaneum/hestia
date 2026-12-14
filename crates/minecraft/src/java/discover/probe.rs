use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::core::fs;
use serde::Serialize;
use tokio::process::Command;

use crate::core::host::Arch;
use crate::java::JavaError;

const TIMEOUT: Duration = Duration::from_secs(15);
const STDERR_LIMIT: usize = 512;
const SCRUBBED_ENV: &[&str] = &[
    "JAVA_HOME",
    "JAVA_TOOL_OPTIONS",
    "JDK_JAVA_OPTIONS",
    "_JAVA_OPTIONS",
    "CLASSPATH",
];

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[tracing::instrument(level = "debug", skip(jar_dir), fields(executable = %executable.display()))]
pub(crate) async fn probe(executable: &Path, jar_dir: &Path) -> Result<ProbeReport, JavaError> {
    let invalid = |reason: String| {
        tracing::debug!(%reason, "java probe failed");
        JavaError::InvalidRuntime {
            path: executable.to_path_buf(),
            reason,
        }
    };

    let jar = install_jar(jar_dir).await?;
    let mut command = Command::new(executable);
    command
        .arg("-cp")
        .arg(&jar)
        .arg(MAIN_CLASS)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    for key in SCRUBBED_ENV {
        command.env_remove(key);
    }
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);

    let started = Instant::now();
    let output = match tokio::time::timeout(TIMEOUT, command.output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => return Err(invalid(format!("failed to start: {error}"))),
        Err(_) => {
            tracing::debug!(timeout = ?TIMEOUT, "java probe timed out");
            return Err(JavaError::ProbeTimedOut {
                path: executable.to_path_buf(),
            });
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stderr: String = stderr.trim().chars().take(STDERR_LIMIT).collect();
        return Err(invalid(format!("exited with {}: {stderr}", output.status)));
    }

    let report = ProbeReport::parse(&String::from_utf8_lossy(&output.stdout)).map_err(invalid)?;
    tracing::debug!(
        version = %report.version,
        major = report.major,
        vendor = %report.vendor,
        arch = %report.arch,
        elapsed = ?started.elapsed(),
        "java probed"
    );
    Ok(report)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbeReport {
    pub version: String,
    pub major: u32,
    pub vendor: String,
    pub arch: Arch,
    pub home: PathBuf,
}

impl ProbeReport {
    fn parse(stdout: &str) -> Result<Self, String> {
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

const FILE_NAME: &str = "hestia-java.jar";
const BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/java/libs/hestia-java.jar"));

const MAIN_CLASS: &str = "hestia.probe.JavaProbe";

async fn install_jar(dir: &Path) -> Result<PathBuf, JavaError> {
    let target = dir.join(FILE_NAME);
    if tokio::fs::read(&target)
        .await
        .is_ok_and(|existing| existing == BYTES)
    {
        return Ok(target);
    }

    fs::write_atomic(&target, BYTES)
        .await
        .map_err(JavaError::io(&target))?;
    tracing::debug!(path = %target.display(), "probe jar installed");
    Ok(target)
}
