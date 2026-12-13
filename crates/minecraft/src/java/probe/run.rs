use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::process::Command;

use super::{ProbeReport, jar};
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

    let jar = jar::install(jar_dir).await?;
    let mut command = Command::new(executable);
    command
        .arg("-cp")
        .arg(&jar)
        .arg(jar::MAIN_CLASS)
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
