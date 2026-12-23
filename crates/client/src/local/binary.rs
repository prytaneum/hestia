use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;
use ts_rs::TS;

use super::autostart;
use crate::{ClientError, ContextStore};

const NAME: &str = "hestiad";
const VERSION_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DaemonBinary")]
pub struct LocalBinary {
    pub path: PathBuf,
    pub custom: bool,
    pub missing: bool,
    pub autostart_available: bool,
}

impl LocalBinary {
    fn new(path: PathBuf, custom: bool) -> Self {
        Self {
            missing: !path.is_file(),
            autostart_available: autostart::available(&path),
            path,
            custom,
        }
    }
}

pub fn locate(store: &ContextStore) -> Result<Option<LocalBinary>, ClientError> {
    Ok(match store.daemon_binary()? {
        Some(path) => Some(LocalBinary::new(path, true)),
        None => detect().map(|path| LocalBinary::new(path, false)),
    })
}

pub async fn verify(path: &Path) -> Result<PathBuf, ClientError> {
    let path = common::fs::canonical(path)
        .ok()
        .filter(|path| path.is_file())
        .ok_or_else(|| ClientError::DaemonBinaryMissing(path.to_owned()))?;
    let mut command = Command::new(&path);
    command
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(common::process::CREATE_NO_WINDOW);
    let answer = tokio::time::timeout(VERSION_TIMEOUT, command.output()).await;
    let genuine = matches!(
        answer,
        Ok(Ok(output)) if output.status.success()
            && String::from_utf8_lossy(&output.stdout).split_whitespace().next() == Some(NAME)
    );
    if genuine {
        Ok(path)
    } else {
        Err(ClientError::InvalidDaemonBinary(path))
    }
}

pub fn detect() -> Option<PathBuf> {
    let file = if cfg!(windows) {
        format!("{NAME}.exe")
    } else {
        NAME.to_owned()
    };
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(&file)));
    let on_path = std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(&file))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    beside
        .into_iter()
        .chain(registered(&file))
        .chain(on_path)
        .find(|candidate| candidate.is_file())
        .map(|found| common::fs::canonical(&found).unwrap_or(found))
}

#[cfg(windows)]
fn registered(file: &str) -> Option<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    const APP_PATHS: &str = r"Software\Microsoft\Windows\CurrentVersion\App Paths";
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(format!(r"{APP_PATHS}\{file}"))
        .and_then(|key| key.get_value::<String, _>(""))
        .ok()
        .map(PathBuf::from)
}

#[cfg(not(windows))]
fn registered(_: &str) -> Option<PathBuf> {
    None
}
