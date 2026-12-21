use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::DbError;

#[derive(Debug, Clone)]
pub struct ServerJoinRecord {
    pub host: String,
    pub port: u16,
    pub joined_at: DateTime<Utc>,
}

pub struct ServerJoins<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ServerJoins<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn of(&self, instance_id: Uuid) -> Result<Vec<ServerJoinRecord>, DbError> {
        Ok(sqlx::query_as!(
            ServerJoinRecord,
            r#"SELECT host, port AS "port: u16", joined_at AS "joined_at: DateTime<Utc>"
               FROM server_joins
               WHERE instance_id = ?"#,
            instance_id
        )
        .fetch_all(self.pool)
        .await?)
    }

    pub async fn record(
        &self,
        instance_id: Uuid,
        host: &str,
        port: u16,
        at: DateTime<Utc>,
    ) -> Result<(), DbError> {
        sqlx::query!(
            "INSERT INTO server_joins (instance_id, host, port, joined_at) VALUES (?, ?, ?, ?)
             ON CONFLICT (instance_id, host, port) DO UPDATE SET joined_at = excluded.joined_at",
            instance_id,
            host,
            port,
            at
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }

    pub async fn forget(&self, instance_id: Uuid, host: &str, port: u16) -> Result<(), DbError> {
        sqlx::query!(
            "DELETE FROM server_joins WHERE instance_id = ? AND host = ? AND port = ?",
            instance_id,
            host,
            port
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }
}
