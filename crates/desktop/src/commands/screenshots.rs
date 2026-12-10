//! Screenshots are read where the game wrote them, so the webview has to be let
//! into each instance's own folder before an `asset:` URL resolves.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

const DIR: &str = "screenshots";

#[tauri::command]
pub fn screenshots_allow(app: AppHandle, dirs: Vec<String>) -> Result<(), String> {
    let home = common::paths::data_home(None);
    for dir in dirs {
        let path = PathBuf::from(dir);
        let Some(folder) = instance_screenshots(&home, &path) else {
            return Err(format!("{} is not a screenshots folder", path.display()));
        };
        app.asset_protocol_scope()
            .allow_directory(&folder, false)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The canonical `<home>/instances/<slug>/data/screenshots` `path` names, resolved
/// first so a link cannot pass for one.
fn instance_screenshots(home: &Path, path: &Path) -> Option<PathBuf> {
    let path = path.canonicalize().ok()?;
    let instances = home.canonicalize().ok()?.join("instances");
    let parts: Vec<_> = path.strip_prefix(instances).ok()?.iter().collect();
    let placed = matches!(parts[..], [_, data, dir] if data == "data" && dir == DIR);
    (placed && path.is_dir()).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::instance_screenshots;

    #[test]
    fn only_an_instances_own_screenshots_folder_is_let_through() {
        let home = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let at = |relative: &str| home.path().join(relative);
        for dir in [
            "instances/cozy/data/screenshots/sub",
            "instances/cozy/screenshots",
            "instances/cozy/data/saves/screenshots",
            "instances/data/screenshots",
            "servers/cozy/data/screenshots",
            "sandbox/tidy/data/screenshots",
            "screenshots",
        ] {
            std::fs::create_dir_all(at(dir)).unwrap();
        }
        std::fs::create_dir_all(outside.path().join("instances/cozy/data/screenshots")).unwrap();
        std::fs::create_dir_all(at("instances/file/data")).unwrap();
        std::fs::write(at("instances/file/data/screenshots"), b"").unwrap();

        let allowed = at("instances/cozy/data/screenshots");
        assert_eq!(
            instance_screenshots(home.path(), &allowed),
            Some(allowed.canonicalize().unwrap())
        );
        for refused in [
            "instances/cozy/data/screenshots/sub",
            "instances/cozy/screenshots",
            "instances/cozy/data/saves/screenshots",
            "instances/data/screenshots",
            "servers/cozy/data/screenshots",
            "sandbox/tidy/data/screenshots",
            "screenshots",
            "instances/cozy/data/screenshots/..",
            "instances/cozy/data/screenshots/../../../../screenshots",
            "instances/file/data/screenshots",
            "instances/gone/data/screenshots",
        ] {
            assert_eq!(
                instance_screenshots(home.path(), &at(refused)),
                None,
                "{refused}"
            );
        }
        assert_eq!(
            instance_screenshots(
                home.path(),
                &outside.path().join("instances/cozy/data/screenshots")
            ),
            None
        );

        #[cfg(unix)]
        for (slug, target) in [
            (
                "away",
                outside.path().join("instances/cozy/data/screenshots"),
            ),
            ("aside", at("sandbox/tidy/data/screenshots")),
        ] {
            let link = at(&format!("instances/{slug}/data/screenshots"));
            std::fs::create_dir_all(link.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(target, &link).unwrap();
            assert_eq!(instance_screenshots(home.path(), &link), None, "{slug}");
        }
    }
}
