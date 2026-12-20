use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MinecraftInstance {
    pub id: Uuid,
    pub name: String,
    pub game_version: String,
    pub loader: String,
    pub loader_version: Option<String>,
    pub java_runtime: Option<String>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub created_at: DateTime<Utc>,
    pub last_played_at: Option<DateTime<Utc>>,
    pub icon: Option<String>,
}

impl Entity for MinecraftInstance {
    type Id = Uuid;

    const TABLE: &'static str = "instances";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] = &[
        "id",
        "name",
        "game_version",
        "loader",
        "loader_version",
        "java_runtime",
        "memory_max",
        "jvm_args",
        "width",
        "height",
        "created_at",
        "last_played_at",
        "icon",
    ];
    const ORDER_BY: &'static str = "name COLLATE NOCASE";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(&self.name)
            .bind(&self.game_version)
            .bind(&self.loader)
            .bind(&self.loader_version)
            .bind(&self.java_runtime)
            .bind(self.memory_max)
            .bind(&self.jvm_args)
            .bind(self.width)
            .bind(self.height)
            .bind(self.created_at)
            .bind(self.last_played_at)
            .bind(&self.icon)
    }
}

pub struct Instances<'a> {
    pool: &'a SqlitePool,
}

impl Repository for Instances<'_> {
    type Entity = MinecraftInstance;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> Instances<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn all(&self) -> Result<Vec<MinecraftInstance>, DbError> {
        Ok(sqlx::query_as!(
            MinecraftInstance,
            r#"SELECT
                id AS "id: Uuid",
                name,
                game_version,
                loader,
                loader_version,
                java_runtime,
                memory_max AS "memory_max: u32",
                jvm_args,
                width AS "width: u32",
                height AS "height: u32",
                created_at AS "created_at: DateTime<Utc>",
                last_played_at AS "last_played_at: DateTime<Utc>",
                icon
               FROM instances
               ORDER BY last_played_at IS NULL, last_played_at DESC, name COLLATE NOCASE"#
        )
        .fetch_all(self.pool)
        .await?)
    }

    pub async fn set_last_played(&self, id: Uuid, at: DateTime<Utc>) -> Result<bool, DbError> {
        let result = sqlx::query!(
            "UPDATE instances SET last_played_at = ? WHERE id = ?",
            at,
            id
        )
        .execute(self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn set_icon(&self, id: Uuid, icon: Option<&str>) -> Result<bool, DbError> {
        let result = sqlx::query!("UPDATE instances SET icon = ? WHERE id = ?", icon, id)
            .execute(self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
