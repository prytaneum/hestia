use db::Database;

use super::{JavaError, Vendor, settings};

pub struct Java {
    db: Database,
}

impl Java {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn vendor(&self) -> Result<Vendor, JavaError> {
        settings::vendor(&self.db).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_vendor(&self, vendor: Vendor) -> Result<(), JavaError> {
        settings::set_vendor(&self.db, vendor).await
    }
}
