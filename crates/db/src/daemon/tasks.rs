use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use sqlx::SqlitePool;
use sqlx::types::Json;
use uuid::Uuid;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TaskRecord {
    pub id: Uuid,
    pub server_id: Uuid,
    pub action: String,
    pub schedule: String,
    pub enabled: bool,
    pub next_at: Option<DateTime<Utc>>,
    pub last_at: Option<DateTime<Utc>>,
    pub last_error: Option<Json<ErrorPayload>>,
    pub created_at: DateTime<Utc>,
}

impl Entity for TaskRecord {
    type Id = Uuid;

    const TABLE: &'static str = "tasks";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] = &[
        "id",
        "server_id",
        "action",
        "schedule",
        "enabled",
        "next_at",
        "last_at",
        "last_error",
        "created_at",
    ];
    const ORDER_BY: &'static str = "created_at";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(self.server_id)
            .bind(&self.action)
            .bind(&self.schedule)
            .bind(self.enabled)
            .bind(self.next_at)
            .bind(self.last_at)
            .bind(&self.last_error)
            .bind(self.created_at)
    }
}

pub struct Tasks<'a> {
    pool: &'a SqlitePool,
}

impl Repository for Tasks<'_> {
    type Entity = TaskRecord;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> Tasks<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn of(&self, server: &Uuid) -> Result<Vec<TaskRecord>, DbError> {
        Ok(
            sqlx::query_as("SELECT * FROM tasks WHERE server_id = ? ORDER BY created_at")
                .bind(server)
                .fetch_all(self.pool)
                .await?,
        )
    }

    pub async fn planned(&self) -> Result<Vec<TaskRecord>, DbError> {
        Ok(sqlx::query_as(
            "SELECT * FROM tasks WHERE enabled = 1 AND next_at IS NOT NULL ORDER BY created_at",
        )
        .fetch_all(self.pool)
        .await?)
    }

    pub async fn set_next(&self, id: &Uuid, next: Option<DateTime<Utc>>) -> Result<(), DbError> {
        sqlx::query("UPDATE tasks SET next_at = ? WHERE id = ?")
            .bind(next)
            .bind(id)
            .execute(self.pool)
            .await?;
        Ok(())
    }

    pub async fn set_last(
        &self,
        id: &Uuid,
        at: DateTime<Utc>,
        error: Option<ErrorPayload>,
    ) -> Result<(), DbError> {
        sqlx::query("UPDATE tasks SET last_at = ?, last_error = ? WHERE id = ?")
            .bind(at)
            .bind(error.map(Json))
            .bind(id)
            .execute(self.pool)
            .await?;
        Ok(())
    }
}
