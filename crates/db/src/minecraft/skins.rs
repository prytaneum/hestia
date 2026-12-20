use chrono::{DateTime, Utc};
use sqlx::SqlitePool;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MinecraftSkin {
    pub key: String,
    pub name: String,
    pub variant: String,
    pub added_at: DateTime<Utc>,
}

impl Entity for MinecraftSkin {
    type Id = String;

    const TABLE: &'static str = "minecraft_skins";
    const PRIMARY_KEY: &'static str = "key";
    const COLUMNS: &'static [&'static str] = &["key", "name", "variant", "added_at"];
    const ORDER_BY: &'static str = "added_at DESC";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(&self.key)
            .bind(&self.name)
            .bind(&self.variant)
            .bind(self.added_at)
    }
}

pub struct MinecraftSkins<'a> {
    pool: &'a SqlitePool,
}

impl Repository for MinecraftSkins<'_> {
    type Entity = MinecraftSkin;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> MinecraftSkins<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn all(&self) -> Result<Vec<MinecraftSkin>, DbError> {
        Ok(sqlx::query_as!(
            MinecraftSkin,
            r#"SELECT
                key,
                name,
                variant,
                added_at AS "added_at: DateTime<Utc>"
               FROM minecraft_skins ORDER BY added_at DESC"#
        )
        .fetch_all(self.pool)
        .await?)
    }
}
