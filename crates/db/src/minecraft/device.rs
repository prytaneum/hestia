use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct XboxDevice {
    pub key_id: Uuid,
    pub private_key: String,
    pub token: String,
    pub not_after: DateTime<Utc>,
}

impl Entity for XboxDevice {
    type Id = Uuid;

    const TABLE: &'static str = "xbox_devices";
    const PRIMARY_KEY: &'static str = "key_id";
    const COLUMNS: &'static [&'static str] = &["key_id", "private_key", "token", "not_after"];
    const ORDER_BY: &'static str = "not_after DESC";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.key_id)
            .bind(&self.private_key)
            .bind(&self.token)
            .bind(self.not_after)
    }
}

pub struct XboxDevices<'a> {
    pool: &'a SqlitePool,
}

impl Repository for XboxDevices<'_> {
    type Entity = XboxDevice;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> XboxDevices<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn current(&self) -> Result<Option<XboxDevice>, DbError> {
        Ok(sqlx::query_as!(
            XboxDevice,
            r#"SELECT
                key_id AS "key_id: Uuid",
                private_key,
                token,
                not_after AS "not_after: DateTime<Utc>"
               FROM xbox_devices ORDER BY not_after DESC LIMIT 1"#
        )
        .fetch_optional(self.pool)
        .await?)
    }

    pub async fn replace(&self, device: &XboxDevice) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!("DELETE FROM xbox_devices WHERE key_id <> ?", device.key_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query!(
            "INSERT INTO xbox_devices (key_id, private_key, token, not_after)
             VALUES (?, ?, ?, ?)
             ON CONFLICT (key_id) DO UPDATE SET
                private_key = excluded.private_key,
                token = excluded.token,
                not_after = excluded.not_after",
            device.key_id,
            device.private_key,
            device.token,
            device.not_after,
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
