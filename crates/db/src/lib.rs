mod connect;
pub mod daemon;
pub mod minecraft;
pub mod repository;
pub mod settings;

use std::path::Path;

use sqlx::SqlitePool;
use sqlx::migrate::Migrator;

pub use daemon::DaemonDatabase;
pub use repository::{Entity, Repository};

static MIGRATOR: Migrator = sqlx::migrate!("migrations/home");

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    #[tracing::instrument(skip_all, fields(path = %path.display()))]
    pub async fn open(path: &Path) -> Result<Self, DbError> {
        Ok(Self {
            pool: connect::connect(path, &MIGRATOR).await?,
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
