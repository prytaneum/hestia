use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct JavaRuntime {
    pub id: Uuid,
    pub path: String,
    pub major: u32,
    pub version: String,
    pub vendor: String,
    pub arch: String,
    pub added_at: DateTime<Utc>,
}

impl Entity for JavaRuntime {
    type Id = Uuid;

    const TABLE: &'static str = "java_runtimes";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] = &[
        "id", "path", "major", "version", "vendor", "arch", "added_at",
    ];
    const ORDER_BY: &'static str = "major DESC, added_at";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(&self.path)
            .bind(self.major)
            .bind(&self.version)
            .bind(&self.vendor)
            .bind(&self.arch)
            .bind(self.added_at)
    }
}

pub struct JavaRuntimes<'a> {
    pool: &'a SqlitePool,
}

impl Repository for JavaRuntimes<'_> {
    type Entity = JavaRuntime;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> JavaRuntimes<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }
}
