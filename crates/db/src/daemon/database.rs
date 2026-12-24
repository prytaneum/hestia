use std::path::Path;

use sqlx::SqlitePool;
use sqlx::migrate::Migrator;

use super::{Backups, Servers, Tasks};
use crate::connect::connect;
use crate::{ContentSources, DbError};

static MIGRATOR: Migrator = sqlx::migrate!("migrations/daemon");

#[derive(Clone)]
pub struct DaemonDatabase {
    pool: SqlitePool,
}

impl DaemonDatabase {
    #[tracing::instrument(skip_all, fields(path = %path.display()))]
    pub async fn open(path: &Path) -> Result<Self, DbError> {
        Ok(Self {
            pool: connect(path, &MIGRATOR).await?,
        })
    }

    pub fn servers(&self) -> Servers<'_> {
        Servers::new(&self.pool)
    }

    pub fn content_sources(&self) -> ContentSources {
        ContentSources::new(&self.pool, "server_sources")
    }

    pub fn backups(&self) -> Backups<'_> {
        Backups::new(&self.pool)
    }

    pub fn tasks(&self) -> Tasks<'_> {
        Tasks::new(&self.pool)
    }
}
