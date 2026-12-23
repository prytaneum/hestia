use sqlx::SqlitePool;
use uuid::Uuid;

use crate::DbError;

#[derive(Debug, Clone)]
pub struct SyncParticipation {
    pub excluded: bool,
    pub agreed: Option<String>,
}

pub struct InstanceSync<'a> {
    pool: &'a SqlitePool,
}

impl<'a> InstanceSync<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn shared(&self, kind: &str) -> Result<Option<String>, DbError> {
        Ok(
            sqlx::query_scalar!("SELECT entries FROM synced_files WHERE kind = ?", kind)
                .fetch_optional(self.pool)
                .await?,
        )
    }

    pub async fn set_shared(&self, kind: &str, entries: &str) -> Result<(), DbError> {
        sqlx::query!(
            "INSERT INTO synced_files (kind, entries) VALUES (?, ?)
             ON CONFLICT (kind) DO UPDATE SET entries = excluded.entries",
            kind,
            entries
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }

    pub async fn disable(&self, kind: &str) -> Result<(), DbError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query!("DELETE FROM synced_files WHERE kind = ?", kind)
            .execute(&mut *transaction)
            .await?;
        sqlx::query!(
            "UPDATE instance_sync SET agreed = NULL WHERE kind = ?",
            kind
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn participation(
        &self,
        instance_id: Uuid,
        kind: &str,
    ) -> Result<Option<SyncParticipation>, DbError> {
        Ok(sqlx::query_as!(
            SyncParticipation,
            r#"SELECT excluded AS "excluded: bool", agreed
               FROM instance_sync
               WHERE instance_id = ? AND kind = ?"#,
            instance_id,
            kind
        )
        .fetch_optional(self.pool)
        .await?)
    }

    pub async fn settle(
        &self,
        instance_id: Uuid,
        kind: &str,
        shared: &str,
        agreed: &str,
    ) -> Result<(), DbError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query!(
            "UPDATE synced_files SET entries = ? WHERE kind = ?",
            shared,
            kind
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query!(
            "INSERT INTO instance_sync (instance_id, kind, agreed) VALUES (?, ?, ?)
             ON CONFLICT (instance_id, kind) DO UPDATE SET agreed = excluded.agreed",
            instance_id,
            kind,
            agreed
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub async fn set_excluded(
        &self,
        instance_id: Uuid,
        kind: &str,
        excluded: bool,
    ) -> Result<(), DbError> {
        sqlx::query!(
            "INSERT INTO instance_sync (instance_id, kind, excluded) VALUES (?, ?, ?)
             ON CONFLICT (instance_id, kind)
             DO UPDATE SET excluded = excluded.excluded, agreed = NULL",
            instance_id,
            kind,
            excluded
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }

    pub async fn forget(&self, instance_id: Uuid, kind: Option<&str>) -> Result<(), DbError> {
        sqlx::query!(
            "UPDATE instance_sync SET agreed = NULL
             WHERE instance_id = ?1 AND kind = IFNULL(?2, kind)",
            instance_id,
            kind
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }

    pub async fn copy(&self, from: Uuid, to: Uuid) -> Result<(), DbError> {
        sqlx::query!(
            "INSERT INTO instance_sync (instance_id, kind, excluded, agreed)
             SELECT ?1, kind, excluded, agreed FROM instance_sync WHERE instance_id = ?2",
            to,
            from
        )
        .execute(self.pool)
        .await?;
        Ok(())
    }
}
