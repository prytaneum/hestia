use std::path::PathBuf;

use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct InstancePaths {
    pub instances: PathBuf,
    pub staging: PathBuf,
    pub thumbnails: PathBuf,
}

impl InstancePaths {
    pub fn instance(&self, id: Uuid) -> PathBuf {
        self.instances.join(id.to_string())
    }

    pub(crate) fn icon(&self, id: Uuid, key: Uuid) -> PathBuf {
        self.instance(id).join(format!(".hestia-icon-{key}.png"))
    }

    pub(crate) fn screenshots(&self, id: Uuid) -> PathBuf {
        self.instance(id).join("screenshots")
    }

    pub(crate) fn instance_thumbnails(&self, id: Uuid) -> PathBuf {
        self.thumbnails.join(id.to_string())
    }

    pub(crate) fn staging_dir(&self, label: &str, id: &str) -> PathBuf {
        self.staging
            .join(format!("instance-{label}-{id}-{}", Uuid::new_v4()))
    }
}
