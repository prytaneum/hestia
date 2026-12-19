use sqlx::SqlitePool;
use uuid::Uuid;

use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct InstancePack {
    pub instance_id: Uuid,
    pub name: String,
    pub version: String,
    pub provider: Option<String>,
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub icon_url: Option<String>,
    pub url: Option<String>,
    pub files: String,
    pub blocked: String,
}

impl Entity for InstancePack {
    type Id = Uuid;

    const TABLE: &'static str = "instance_packs";
    const PRIMARY_KEY: &'static str = "instance_id";
    const COLUMNS: &'static [&'static str] = &[
        "instance_id",
        "name",
        "version",
        "provider",
        "project_id",
        "version_id",
        "icon_url",
        "url",
        "files",
        "blocked",
    ];
    const ORDER_BY: &'static str = "name COLLATE NOCASE";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.instance_id)
            .bind(&self.name)
            .bind(&self.version)
            .bind(&self.provider)
            .bind(&self.project_id)
            .bind(&self.version_id)
            .bind(&self.icon_url)
            .bind(&self.url)
            .bind(&self.files)
            .bind(&self.blocked)
    }
}

pub struct InstancePacks<'a> {
    pool: &'a SqlitePool,
}

impl Repository for InstancePacks<'_> {
    type Entity = InstancePack;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> InstancePacks<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }
}
