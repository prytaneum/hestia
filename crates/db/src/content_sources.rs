use std::collections::HashMap;

use sqlx::types::Json;
use sqlx::{AssertSqlSafe, SqlitePool};
use uuid::Uuid;

use crate::DbError;

#[derive(Clone)]
pub struct ContentSources {
    pool: SqlitePool,
    table: &'static str,
}

impl ContentSources {
    pub(crate) fn new(pool: &SqlitePool, table: &'static str) -> Self {
        Self {
            pool: pool.clone(),
            table,
        }
    }

    pub async fn of(&self, owner: Uuid) -> Result<HashMap<String, String>, DbError> {
        let sql = format!(
            "SELECT file_key, provider FROM {} WHERE owner_id = ?",
            self.table
        );
        let rows: Vec<(String, String)> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(owner)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().collect())
    }

    pub async fn set(&self, owner: Uuid, file_key: &str, provider: &str) -> Result<(), DbError> {
        let sql = format!(
            "INSERT INTO {} (owner_id, file_key, provider) VALUES (?, ?, ?)
             ON CONFLICT (owner_id, file_key) DO UPDATE SET provider = excluded.provider",
            self.table
        );
        sqlx::query(AssertSqlSafe(sql))
            .bind(owner)
            .bind(file_key)
            .bind(provider)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn set_all(
        &self,
        owner: Uuid,
        providers: &HashMap<String, String>,
    ) -> Result<(), DbError> {
        let sql = format!(
            "INSERT INTO {} (owner_id, file_key, provider)
             SELECT ?, key, value FROM json_each(?)",
            self.table
        );
        sqlx::query(AssertSqlSafe(sql))
            .bind(owner)
            .bind(Json(providers))
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn copy(&self, from: Uuid, to: Uuid) -> Result<(), DbError> {
        let sql = format!(
            "INSERT INTO {table} (owner_id, file_key, provider)
             SELECT ?1, file_key, provider FROM {table} WHERE owner_id = ?2",
            table = self.table
        );
        sqlx::query(AssertSqlSafe(sql))
            .bind(to)
            .bind(from)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
