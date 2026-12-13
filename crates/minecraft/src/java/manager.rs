use std::path::Path;

use db::Database;

use super::{JavaError, JavaPaths, ProbeReport, Vendor, probe, settings};

pub struct Java {
    db: Database,
    paths: JavaPaths,
}

impl Java {
    pub fn new(db: Database, paths: JavaPaths) -> Self {
        Self { db, paths }
    }

    pub async fn vendor(&self) -> Result<Vendor, JavaError> {
        settings::vendor(&self.db).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_vendor(&self, vendor: Vendor) -> Result<(), JavaError> {
        settings::set_vendor(&self.db, vendor).await
    }

    pub async fn probe(&self, executable: &Path) -> Result<ProbeReport, JavaError> {
        probe::probe(executable, &self.paths.probe_dir()).await
    }
}
