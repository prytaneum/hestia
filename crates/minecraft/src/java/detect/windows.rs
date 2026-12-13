use std::env;
use std::path::PathBuf;

use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};

use super::candidates::Candidates;

const JAVA_HOME_KEYS: &[&str] = &[
    r"SOFTWARE\JavaSoft\Java Runtime Environment",
    r"SOFTWARE\JavaSoft\Java Development Kit",
    r"SOFTWARE\JavaSoft\JRE",
    r"SOFTWARE\JavaSoft\JDK",
];
const MSI_KEYS: &[&str] = &[
    r"SOFTWARE\Eclipse Adoptium\JRE",
    r"SOFTWARE\Eclipse Adoptium\JDK",
    r"SOFTWARE\Eclipse Foundation\JDK",
    r"SOFTWARE\AdoptOpenJDK\JRE",
    r"SOFTWARE\AdoptOpenJDK\JDK",
    r"SOFTWARE\Microsoft\JDK",
];
const INSTALLATION_KEYS: &[&str] = &[r"SOFTWARE\Azul Systems\Zulu", r"SOFTWARE\BellSoft\Liberica"];
const PROGRAM_FILES_VARS: &[&str] = &["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"];
const VENDOR_DIRS: &[&str] = &[
    "Java",
    "Eclipse Adoptium",
    "AdoptOpenJDK",
    "Zulu",
    "Microsoft",
    "BellSoft",
    "Amazon Corretto",
];
const STORE_LAUNCHER_RUNTIME: &str =
    r"Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local\runtime";

pub(super) fn add(candidates: &mut Candidates) {
    for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
        for key in JAVA_HOME_KEYS {
            candidates.homes.extend(values(key, "", "JavaHome", view));
        }
        for key in MSI_KEYS {
            candidates
                .homes
                .extend(values(key, r"hotspot\MSI", "Path", view));
        }
        for key in INSTALLATION_KEYS {
            candidates
                .homes
                .extend(values(key, "", "InstallationPath", view));
        }
    }

    for var in PROGRAM_FILES_VARS {
        if let Some(program_files) = env::var_os(var) {
            for vendor in VENDOR_DIRS {
                candidates.root(PathBuf::from(&program_files).join(vendor));
            }
        }
    }

    if let Some(app_data) = env::var_os("APPDATA") {
        candidates.minecraft_runtime(PathBuf::from(app_data).join(r".minecraft\runtime"));
    }
    if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
        candidates.minecraft_runtime(PathBuf::from(local_app_data).join(STORE_LAUNCHER_RUNTIME));
    }
}

fn values(key: &str, suffix: &str, value: &str, view: u32) -> Vec<PathBuf> {
    let Ok(parent) =
        RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(key, KEY_READ | view)
    else {
        return Vec::new();
    };
    parent
        .enum_keys()
        .filter_map(Result::ok)
        .filter_map(|version| {
            let path = if suffix.is_empty() {
                version
            } else {
                format!(r"{version}\{suffix}")
            };
            parent
                .open_subkey_with_flags(path, KEY_READ | view)
                .and_then(|subkey| subkey.get_value::<String, _>(value))
                .ok()
        })
        .map(PathBuf::from)
        .collect()
}
