use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MinecraftAccount {
    pub id: Uuid,
    pub name: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: DateTime<Utc>,
    pub active: bool,
}

impl Entity for MinecraftAccount {
    type Id = Uuid;

    const TABLE: &'static str = "minecraft_accounts";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] = &[
        "id",
        "name",
        "access_token",
        "refresh_token",
        "expires_at",
        "active",
    ];
    const ORDER_BY: &'static str = "name COLLATE NOCASE";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(&self.name)
            .bind(&self.access_token)
            .bind(&self.refresh_token)
            .bind(self.expires_at)
            .bind(self.active)
    }
}

pub struct Accounts<'a> {
    pool: &'a SqlitePool,
}

impl Repository for Accounts<'_> {
    type Entity = MinecraftAccount;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> Accounts<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn active(&self) -> Result<Option<MinecraftAccount>, DbError> {
        Ok(sqlx::query_as!(
            MinecraftAccount,
            r#"SELECT
                id AS "id: Uuid",
                name,
                access_token,
                refresh_token,
                expires_at AS "expires_at: DateTime<Utc>",
                active AS "active: bool"
               FROM minecraft_accounts WHERE active = 1"#
        )
        .fetch_optional(self.pool)
        .await?)
    }

    pub async fn set_active(&self, id: Uuid) -> Result<bool, DbError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query!("UPDATE minecraft_accounts SET active = 0 WHERE active = 1")
            .execute(&mut *tx)
            .await?;
        let found = sqlx::query!("UPDATE minecraft_accounts SET active = 1 WHERE id = ?", id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            > 0;

        if found {
            tx.commit().await?;
        }
        Ok(found)
    }

    pub async fn update_tokens(
        &self,
        id: Uuid,
        access_token: &str,
        refresh_token: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<bool, DbError> {
        let result = sqlx::query!(
            "UPDATE minecraft_accounts
             SET access_token = ?, refresh_token = ?, expires_at = ?
             WHERE id = ?",
            access_token,
            refresh_token,
            expires_at,
            id,
        )
        .execute(self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn remove(&self, id: Uuid) -> Result<bool, DbError> {
        let mut tx = self.pool.begin().await?;

        let Some(row) = sqlx::query!(
            r#"SELECT active AS "active: bool" FROM minecraft_accounts WHERE id = ?"#,
            id
        )
        .fetch_optional(&mut *tx)
        .await?
        else {
            return Ok(false);
        };

        sqlx::query!("DELETE FROM minecraft_accounts WHERE id = ?", id)
            .execute(&mut *tx)
            .await?;

        if row.active {
            sqlx::query!(
                "UPDATE minecraft_accounts SET active = 1 WHERE id = (
                    SELECT id FROM minecraft_accounts ORDER BY name COLLATE NOCASE LIMIT 1
                )"
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(true)
    }
}
