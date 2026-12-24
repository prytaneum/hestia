use std::path::Path;

use sqlx::SqlitePool;
use sqlx::migrate::Migrator;

use crate::connect::connect;
use crate::{ContentSources, DbError, minecraft, settings};

static MIGRATOR: Migrator = sqlx::migrate!("migrations/home");

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    #[tracing::instrument(skip_all, fields(path = %path.display()))]
    pub async fn open(path: &Path) -> Result<Self, DbError> {
        Ok(Self {
            pool: connect(path, &MIGRATOR).await?,
        })
    }

    pub fn minecraft_accounts(&self) -> minecraft::Accounts<'_> {
        minecraft::Accounts::new(&self.pool)
    }

    pub fn xbox_devices(&self) -> minecraft::XboxDevices<'_> {
        minecraft::XboxDevices::new(&self.pool)
    }

    pub fn java_runtimes(&self) -> minecraft::JavaRuntimes<'_> {
        minecraft::JavaRuntimes::new(&self.pool)
    }

    pub fn instances(&self) -> minecraft::Instances<'_> {
        minecraft::Instances::new(&self.pool)
    }

    pub fn instance_packs(&self) -> minecraft::InstancePacks<'_> {
        minecraft::InstancePacks::new(&self.pool)
    }

    pub fn content_sources(&self) -> ContentSources {
        ContentSources::new(&self.pool, "instance_sources")
    }

    pub fn instance_sync(&self) -> minecraft::InstanceSync<'_> {
        minecraft::InstanceSync::new(&self.pool)
    }

    pub fn server_joins(&self) -> minecraft::ServerJoins<'_> {
        minecraft::ServerJoins::new(&self.pool)
    }

    pub fn minecraft_skins(&self) -> minecraft::MinecraftSkins<'_> {
        minecraft::MinecraftSkins::new(&self.pool)
    }

    pub fn settings(&self) -> settings::Settings<'_> {
        settings::Settings::new(&self.pool)
    }
}
