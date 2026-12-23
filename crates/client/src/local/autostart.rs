use std::path::Path;

use crate::ClientError;

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const RUN_VALUE: &str = "hestiad";

pub fn available(binary: &Path) -> bool {
    cfg!(windows) || super::systemd::manages(binary)
}

pub fn transfer(from: &Path, to: Option<&Path>) -> Result<(), ClientError> {
    if to == Some(from) || !enabled(from)? {
        return Ok(());
    }
    match to {
        Some(to) if available(to) => set(to, true),
        _ => set(from, false),
    }
}

#[cfg(windows)]
pub fn enabled(_: &Path) -> Result<bool, ClientError> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    Ok(RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN_KEY)
        .and_then(|key| key.get_raw_value(RUN_VALUE))
        .is_ok())
}

#[cfg(windows)]
pub fn set(binary: &Path, on: bool) -> Result<(), ClientError> {
    use std::io::ErrorKind;

    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(RUN_KEY)
        .map_err(ClientError::io(RUN_KEY))?;
    let result = if on {
        key.set_value(RUN_VALUE, &format!("\"{}\"", binary.display()))
    } else {
        key.delete_value(RUN_VALUE)
    };
    match result {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        result => result.map_err(ClientError::io(RUN_KEY)),
    }
}

#[cfg(not(windows))]
pub fn enabled(binary: &Path) -> Result<bool, ClientError> {
    Ok(super::systemd::manages(binary) && super::systemd::user_unit("is-enabled"))
}

#[cfg(not(windows))]
pub fn set(binary: &Path, on: bool) -> Result<(), ClientError> {
    if !super::systemd::manages(binary) {
        return Err(ClientError::AutostartUnavailable);
    }
    let action = if on { "enable" } else { "disable" };
    if super::systemd::user_unit(action) {
        Ok(())
    } else {
        Err(ClientError::ServiceFailed(action))
    }
}
