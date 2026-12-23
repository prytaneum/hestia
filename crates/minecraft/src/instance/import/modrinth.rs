use std::path::{Path, PathBuf};

use async_trait::async_trait;
use serde::Deserialize;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection, FromRow, SqliteConnection};

use super::importer::Importer;
use super::{Candidate, ImportFiles};
use crate::content::{InstallRequest, ProviderId};
use crate::instance::InstanceError;
use crate::instance::icon::read_png;
use crate::launch::client::Resolution;
use crate::loader::{LoaderKind, Loaders};

const NAME: &str = "Modrinth App";
const DATABASE: &str = "app.db";
const PROFILES: &str = "profiles";
const MODPACK_LINK: &str = "modrinth_modpack";

const INSTANCES: &str = "
    SELECT i.path, i.name, i.icon_path, cs.game_version, cs.loader, cs.loader_version,
        link.link_kind, link.modrinth_project_id, link.modrinth_version_id,
        json(overrides.overrides) AS overrides
    FROM instances i
    JOIN instance_content_sets cs ON cs.id = i.applied_content_set_id
    LEFT JOIN instance_links link ON link.instance_id = i.id
    LEFT JOIN instance_launch_overrides overrides ON overrides.instance_id = i.id
";

#[derive(FromRow)]
struct Row {
    path: String,
    name: String,
    icon_path: Option<String>,
    game_version: String,
    loader: String,
    loader_version: Option<String>,
    link_kind: Option<String>,
    modrinth_project_id: Option<String>,
    modrinth_version_id: Option<String>,
    overrides: Option<String>,
}

#[derive(Default, Deserialize)]
struct Overrides {
    memory: Option<Memory>,
    extra_launch_args: Option<Vec<String>>,
    game_resolution: Option<(u32, u32)>,
}

#[derive(Deserialize)]
struct Memory {
    maximum: u32,
}

pub(crate) struct ModrinthApp {
    roots: Vec<PathBuf>,
}

impl ModrinthApp {
    pub(crate) fn new(roots: impl IntoIterator<Item = Option<PathBuf>>) -> Self {
        Self {
            roots: roots.into_iter().flatten().collect(),
        }
    }
}

#[async_trait]
impl Importer for ModrinthApp {
    fn id(&self) -> &str {
        "modrinth_app"
    }

    fn name(&self) -> Option<&str> {
        Some(NAME)
    }

    fn roots(&self) -> Vec<PathBuf> {
        self.roots.clone()
    }

    async fn scan(&self, root: &Path, _: &Loaders) -> Result<Vec<Candidate>, InstanceError> {
        let database = root.join(DATABASE);
        if !tokio::fs::try_exists(&database).await.unwrap_or(false) {
            return Err(InstanceError::ImportNotFound(
                database.display().to_string(),
            ));
        }
        let (profiles, rows) = read(&database)
            .await
            .inspect_err(|error| tracing::warn!(%error, "unreadable Modrinth App database"))
            .map_err(|_| InstanceError::ImportUnsupported(NAME.to_owned()))?;
        let profiles = profiles
            .unwrap_or_else(|| root.to_path_buf())
            .join(PROFILES);
        let mut found = Vec::new();
        for row in rows {
            let dir = profiles.join(&row.path);
            if tokio::fs::metadata(&dir)
                .await
                .is_ok_and(|metadata| metadata.is_dir())
            {
                found.push(candidate(row, dir).await);
            }
        }
        Ok(found)
    }
}

async fn read(database: &Path) -> Result<(Option<PathBuf>, Vec<Row>), sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(database)
        .read_only(true);
    let mut connection = match options.connect().await {
        Ok(connection) => connection,
        Err(_) => options.immutable(true).connect().await?,
    };
    let result = query(&mut connection).await;
    let _ = connection.close().await;
    result
}

async fn query(
    connection: &mut SqliteConnection,
) -> Result<(Option<PathBuf>, Vec<Row>), sqlx::Error> {
    let custom: Option<(Option<String>,)> =
        sqlx::query_as("SELECT custom_dir FROM settings LIMIT 1")
            .fetch_optional(&mut *connection)
            .await
            .unwrap_or_default();
    let rows = sqlx::query_as::<_, Row>(INSTANCES)
        .fetch_all(&mut *connection)
        .await?;
    Ok((
        custom
            .and_then(|(dir,)| dir)
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from),
        rows,
    ))
}

async fn candidate(row: Row, dir: PathBuf) -> Candidate {
    let overrides: Overrides = row
        .overrides
        .as_deref()
        .and_then(|json| serde_json::from_str(json).ok())
        .unwrap_or_default();
    let loader = row.loader.parse::<LoaderKind>().ok();
    let icon = match &row.icon_path {
        Some(path) => read_png(Path::new(path)).await,
        None => None,
    };
    let pack = match (
        row.link_kind.as_deref(),
        row.modrinth_project_id,
        row.modrinth_version_id,
    ) {
        (Some(MODPACK_LINK), Some(project_id), Some(version_id)) => Some(InstallRequest {
            provider: ProviderId::MODRINTH,
            project_id,
            version_id: Some(version_id),
        }),
        _ => None,
    };
    Candidate {
        folder: row.path,
        name: row.name,
        game_version: Some(row.game_version),
        loader_version: row.loader_version.filter(|_| loader.is_some()),
        loader,
        loader_name: Some(row.loader),
        icon,
        memory_max: overrides.memory.map(|memory| memory.maximum),
        jvm_args: overrides.extra_launch_args.filter(|args| !args.is_empty()),
        resolution: overrides
            .game_resolution
            .map(|(width, height)| Resolution { width, height }),
        pack,
        files: ImportFiles::folder(dir),
    }
}
