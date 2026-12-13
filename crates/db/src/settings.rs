use sqlx::SqlitePool;

use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Setting {
    pub key: String,
    pub value: String,
}

impl Entity for Setting {
    type Id = String;

    const TABLE: &'static str = "settings";
    const PRIMARY_KEY: &'static str = "key";
    const COLUMNS: &'static [&'static str] = &["key", "value"];
    const ORDER_BY: &'static str = "key";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query.bind(&self.key).bind(&self.value)
    }
}

pub struct Settings<'a> {
    pool: &'a SqlitePool,
}

impl Repository for Settings<'_> {
    type Entity = Setting;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> Settings<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }
}
