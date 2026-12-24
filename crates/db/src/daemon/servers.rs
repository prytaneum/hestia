use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use sqlx::types::Json;
use uuid::Uuid;

use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ServerRecord {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub ports: Json<BTreeMap<String, u16>>,
    pub memory_max: u32,
    pub jvm_args: Json<Vec<String>>,
    pub java: Option<u32>,
    pub restart_on_crash: bool,
    pub icon: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl Entity for ServerRecord {
    type Id = Uuid;

    const TABLE: &'static str = "servers";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] = &[
        "id",
        "name",
        "software",
        "software_version",
        "game_version",
        "ports",
        "memory_max",
        "jvm_args",
        "java",
        "restart_on_crash",
        "icon",
        "created_at",
    ];
    const ORDER_BY: &'static str = "name COLLATE NOCASE";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(&self.name)
            .bind(&self.software)
            .bind(&self.software_version)
            .bind(&self.game_version)
            .bind(&self.ports)
            .bind(self.memory_max)
            .bind(&self.jvm_args)
            .bind(self.java)
            .bind(self.restart_on_crash)
            .bind(&self.icon)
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

    pub async fn by_name(&self, name: &str) -> Result<Option<ServerRecord>, DbError> {
        Ok(sqlx::query_as(
            "SELECT id, name, software, software_version, game_version, ports, memory_max, \
             jvm_args, java, restart_on_crash, icon, created_at FROM servers WHERE name = ? COLLATE NOCASE",
        )
        .bind(name)
        .fetch_optional(self.pool)
        .await?)
    }

    pub async fn ports(&self) -> Result<Vec<(Uuid, String, Json<BTreeMap<String, u16>>)>, DbError> {
        Ok(sqlx::query_as("SELECT id, name, ports FROM servers")
            .fetch_all(self.pool)
            .await?)
    }

    pub async fn pack(&self, id: &Uuid) -> Result<Option<String>, DbError> {
        let pack: Option<Option<String>> =
            sqlx::query_scalar("SELECT pack FROM servers WHERE id = ?")
                .bind(id)
                .fetch_optional(self.pool)
                .await?;
        Ok(pack.flatten())
    }

    pub async fn set_pack(&self, id: &Uuid, pack: Option<&str>) -> Result<(), DbError> {
        sqlx::query("UPDATE servers SET pack = ? WHERE id = ?")
            .bind(pack)
            .bind(id)
            .execute(self.pool)
            .await?;
        Ok(())
    }

    pub async fn icon_image(&self, id: &Uuid) -> Result<Option<Vec<u8>>, DbError> {
        let image: Option<Option<Vec<u8>>> =
            sqlx::query_scalar("SELECT icon_image FROM servers WHERE id = ?")
                .bind(id)
                .fetch_optional(self.pool)
                .await?;
        Ok(image.flatten())
    }

    pub async fn set_icon(
        &self,
        id: &Uuid,
        icon: Option<&str>,
        image: Option<&[u8]>,
    ) -> Result<(), DbError> {
        sqlx::query("UPDATE servers SET icon = ?, icon_image = ? WHERE id = ?")
            .bind(icon)
            .bind(image)
            .bind(id)
            .execute(self.pool)
            .await?;
        Ok(())
    }

    pub async fn should_run(&self) -> Result<Vec<Uuid>, DbError> {
        Ok(
            sqlx::query_scalar("SELECT id FROM servers WHERE should_run = 1")
                .fetch_all(self.pool)
                .await?,
        )
    }

    pub async fn set_should_run(&self, id: &Uuid, should_run: bool) -> Result<(), DbError> {
        sqlx::query("UPDATE servers SET should_run = ? WHERE id = ?")
            .bind(should_run)
            .bind(id)
            .execute(self.pool)
            .await?;
        Ok(())
    }
}
