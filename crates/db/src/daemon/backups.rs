use std::collections::HashMap;

use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use sqlx::types::Json;
use uuid::Uuid;

use super::ServerRecord;
use crate::DbError;
use crate::repository::{Entity, Repository, SqliteQuery};

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
pub enum BackupKind {
    Manual,
    Automatic,
    BeforeRestore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupServer {
    pub name: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub java: Option<u32>,
    pub restart_on_crash: bool,
    pub content_sources: HashMap<String, String>,
}

impl BackupServer {
    pub fn new(record: ServerRecord, content_sources: HashMap<String, String>) -> Self {
        Self {
            name: record.name,
            software: record.software,
            software_version: record.software_version,
            game_version: record.game_version,
            memory_max: record.memory_max,
            jvm_args: record.jvm_args.0,
            java: record.java,
            restart_on_crash: record.restart_on_crash,
            content_sources,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct BackupContents {
    pub worlds: u64,
    pub content: u64,
    pub other: u64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BackupRecord {
    pub id: Uuid,
    pub server_id: Uuid,
    pub task_id: Option<Uuid>,
    pub kind: BackupKind,
    pub server: Json<BackupServer>,
    pub pack: Option<String>,
    pub size: Option<i64>,
    pub error: Option<Json<ErrorPayload>>,
    pub contents: Json<BackupContents>,
    pub skipped: Json<Vec<String>>,
    pub created_at: DateTime<Utc>,
}

impl Entity for BackupRecord {
    type Id = Uuid;

    const TABLE: &'static str = "backups";
    const PRIMARY_KEY: &'static str = "id";
    const COLUMNS: &'static [&'static str] = &[
        "id",
        "server_id",
        "task_id",
        "kind",
        "server",
        "pack",
        "size",
        "error",
        "contents",
        "skipped",
        "created_at",
    ];
    const ORDER_BY: &'static str = "created_at DESC";

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q> {
        query
            .bind(self.id)
            .bind(self.server_id)
            .bind(self.task_id)
            .bind(self.kind)
            .bind(&self.server)
            .bind(&self.pack)
            .bind(self.size)
            .bind(&self.error)
            .bind(self.contents)
            .bind(&self.skipped)
            .bind(self.created_at)
    }
}

pub struct Backups<'a> {
    pool: &'a SqlitePool,
}

impl Repository for Backups<'_> {
    type Entity = BackupRecord;

    fn pool(&self) -> &SqlitePool {
        self.pool
    }
}

impl<'a> Backups<'a> {
    pub(crate) fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn of(&self, server: &Uuid) -> Result<Vec<BackupRecord>, DbError> {
        Ok(
            sqlx::query_as("SELECT * FROM backups WHERE server_id = ? ORDER BY created_at DESC")
                .bind(server)
                .fetch_all(self.pool)
                .await?,
        )
    }

    pub async fn orphaned(&self) -> Result<Vec<BackupRecord>, DbError> {
        Ok(sqlx::query_as(
            "SELECT * FROM backups WHERE server_id NOT IN (SELECT id FROM servers) \
             ORDER BY created_at DESC",
        )
        .fetch_all(self.pool)
        .await?)
    }

    pub async fn unfinished(&self) -> Result<Vec<BackupRecord>, DbError> {
        Ok(
            sqlx::query_as("SELECT * FROM backups WHERE size IS NULL AND error IS NULL")
                .fetch_all(self.pool)
                .await?,
        )
    }

    pub async fn automatic(
        &self,
        server: &Uuid,
        task: &Uuid,
    ) -> Result<Vec<BackupRecord>, DbError> {
        Ok(sqlx::query_as(
            "SELECT * FROM backups WHERE server_id = ? AND kind = ? \
             AND task_id = ? ORDER BY created_at DESC",
        )
        .bind(server)
        .bind(BackupKind::Automatic)
        .bind(task)
        .fetch_all(self.pool)
        .await?)
    }
}
