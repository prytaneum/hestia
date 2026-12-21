use std::path::PathBuf;

use uuid::Uuid;

use super::Side;

const INSTALLED: &str = ".installed";
const BUNDLE: &str = "hestia";

#[derive(Debug, Clone)]
pub struct GamePaths {
    pub versions: PathBuf,
    pub libraries: PathBuf,
    pub assets: PathBuf,
    pub natives: PathBuf,
    pub cache: PathBuf,
    pub staging: PathBuf,
}

impl GamePaths {
    pub(crate) fn version_dir(&self, id: &str) -> PathBuf {
        self.versions.join(id)
    }

    pub(crate) fn version_file(&self, id: &str, extension: &str) -> PathBuf {
        self.version_dir(id).join(format!("{id}.{extension}"))
    }

    pub(crate) fn game_jar(&self, game: &str, side: Side) -> PathBuf {
        match side {
            Side::Client => self.version_file(game, "jar"),
            Side::Server => self.version_dir(game).join(format!("{game}-server.jar")),
        }
    }

    pub(crate) fn installed_marker(&self, id: &str) -> PathBuf {
        self.version_dir(id).join(INSTALLED)
    }

    pub(crate) fn bundle_dir(&self) -> PathBuf {
        self.libraries.join(BUNDLE)
    }

    pub(crate) fn natives_dir(&self, id: &str) -> PathBuf {
        self.natives.join(id)
    }

    pub(crate) fn asset_indexes(&self) -> PathBuf {
        self.assets.join("indexes")
    }

    pub(crate) fn asset_objects(&self) -> PathBuf {
        self.assets.join("objects")
    }

    pub(crate) fn virtual_assets(&self) -> PathBuf {
        self.assets.join("virtual")
    }

    pub(crate) fn log_configs(&self) -> PathBuf {
        self.assets.join("log_configs")
    }

    pub(crate) fn staging_dir(&self, label: &str, id: &str) -> PathBuf {
        self.staging
            .join(format!("game-{label}-{id}-{}", Uuid::new_v4()))
    }
}
