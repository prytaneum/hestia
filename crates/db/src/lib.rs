pub mod minecraft;
pub mod repository;
pub mod settings;

use std::path::Path;

use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

pub use repository::{Entity, Repository};

static MIGRATOR: Migrator = sqlx::migrate!();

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
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new().connect_with(options).await?;
        MIGRATOR.run(&pool).await?;
        tracing::info!("database ready");
        Ok(Self { pool })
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
