use std::path::PathBuf;

const NAME: &str = "hestiad";

pub fn locate() -> Option<PathBuf> {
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
