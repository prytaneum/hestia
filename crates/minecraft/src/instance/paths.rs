use std::path::PathBuf;

use uuid::Uuid;

const INSTALLED: &str = ".installed";

#[derive(Debug, Clone)]
pub struct InstancePaths {
    pub instances: PathBuf,
    pub versions: PathBuf,
    pub libraries: PathBuf,
    pub assets: PathBuf,
    pub natives: PathBuf,
    pub cache: PathBuf,
    pub staging: PathBuf,
}

impl InstancePaths {
    pub fn instance(&self, id: Uuid) -> PathBuf {
        self.instances.join(id.to_string())
    }

    pub(crate) fn version_dir(&self, id: &str) -> PathBuf {
        self.versions.join(id)
    }

    pub(crate) fn version_file(&self, id: &str, extension: &str) -> PathBuf {
        self.version_dir(id).join(format!("{id}.{extension}"))
    }

    pub(crate) fn installed_marker(&self, id: &str) -> PathBuf {
        self.version_dir(id).join(INSTALLED)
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
            .join(format!("instance-{label}-{id}-{}", Uuid::new_v4()))
    }
}
