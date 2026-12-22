use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ServerRecord {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub game_version: String,
    pub created_at: DateTime<Utc>,
}

impl Entity for ServerRecord {
    type Id = Uuid;

    const TABLE: &'static str = "servers";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] =
        &["id", "name", "software", "game_version", "created_at"];
    const ORDER_BY: &'static str = "name COLLATE NOCASE";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(&self.name)
            .bind(&self.software)
            .bind(&self.game_version)
            .bind(self.created_at)
    }
}

pub struct Servers<'a> {
    pool: &'a SqlitePool,
}

impl Repository for Servers<'_> {
    type Entity = ServerRecord;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> Servers<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, record: &ServerRecord) -> Result<bool, DbError> {
        let result = sqlx::query!(
            "INSERT INTO servers (id, name, software, game_version, created_at)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT DO NOTHING",
            record.id,
            record.name,
            record.software,
            record.game_version,
            record.created_at,
        )
        .execute(self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }
}
