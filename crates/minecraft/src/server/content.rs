use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::download::Progress;
use common::pagination::{Page, Paginated};
use db::daemon::ServerRecord;
use tokio::io::AsyncRead;
use uuid::Uuid;

use super::provider::ContentSupport;
use super::session::{Hold, Session};
use super::shim::Previous;
use super::{ServerError, ServerEvent, ServerManager};
use crate::content::{
    ContentError, ContentFile, ContentKind, DATA_PACKS, Environment, Folder, Imported,
    InstallReport, InstallRequest, Location, Planned, Project, ProviderId, SearchQuery, Sort,
    Target, Update,
};
use crate::core::fs;

const LEVEL_KEY: &str = "level-name";
const DEFAULT_LEVEL: &str = "world";
const EMIT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone)]
pub struct ContentSearch {
    pub provider: ProviderId,
    pub kind: Option<ContentKind>,
    pub text: String,
    pub page: Page,
}

impl ServerManager {
    pub async fn content(
        &self,
        server: &str,
        kind: Option<ContentKind>,
    ) -> Result<Vec<(ContentKind, ContentFile)>, ServerError> {
        let record = self.find(server).await?;
        let mut files = Vec::new();
        for kind in self.kinds(&record, kind)? {
            let location = self.location(&record, kind).await?;
            let found = self.content.list(&location).await?;
            files.extend(found.into_iter().map(|file| (kind, file)));
        }
        Ok(files)
    }

    pub async fn content_updates(
        &self,
        server: &str,
        kind: Option<ContentKind>,
    ) -> Result<Vec<(ContentKind, Update)>, ServerError> {
        let record = self.find(server).await?;
        let target = self.target(&record)?;
        let mut updates = Vec::new();
        for kind in self.kinds(&record, kind)? {
            let location = self.location(&record, kind).await?;
            let found = self.content.updates(&location, &target).await?;
            updates.extend(found.into_iter().map(|update| (kind, update)));
        }
        Ok(updates)
    }

    pub async fn search_content(
        &self,
        server: &str,
        search: ContentSearch,
    ) -> Result<Paginated<Project>, ServerError> {
        let record = self.find(server).await?;
        let query = SearchQuery {
            provider: search.provider,
            kinds: vec![self.kind(&record, search.kind)?],
            text: search.text,
            target: self.target(&record)?,
            sort: Sort::default(),
            categories: Vec::new(),
            environment: Some(Environment::Server),
            page: search.page,
        };
        Ok(self.content.search(&query).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn install_content(
        self: &Arc<Self>,
        server: &str,
        kind: Option<ContentKind>,
        request: InstallRequest,
    ) -> Result<InstallReport, ServerError> {
        let record = self.find(server).await?;
        let kind = self.kind(&record, kind)?;
        let target = self.target(&record)?;
        let hold = self.hold(record.id).await?;
        let manager = self.clone();
        finish(async move {
            let _hold = hold;
            let location = manager.location(&record, kind).await?;
            manager.fetch(record.id, &location, &target, request).await
        })
        .await
    }

    #[tracing::instrument(skip(self, file))]
    pub async fn import_content(
        self: &Arc<Self>,
        server: &str,
        name: &str,
        file: impl AsyncRead + Unpin,
    ) -> Result<Imported, ServerError> {
        let record = self.find(server).await?;
        let support = self.support(&record)?;
        let kind = support
            .kinds
            .iter()
            .copied()
            .find(|kind| kind.accepts(name, false))
            .ok_or_else(|| ContentError::UnsupportedFile(name.to_owned()))?;
        drop(self.hold(record.id).await?);
        let received = self.content.receive(name, file).await?;
        let manager = self.clone();
        finish(async move {
            let imported = manager.place(&record, kind, received.path()).await;
            received.discard().await;
            imported
        })
        .await
    }

    #[tracing::instrument(skip(self))]
    pub async fn toggle_content(
        &self,
        server: &str,
        file_name: &str,
        enabled: bool,
    ) -> Result<String, ServerError> {
        let record = self.find(server).await?;
        let _hold = self.hold(record.id).await?;
        let location = self.locate(&record, file_name).await?;
        Ok(self.content.toggle(&location, file_name, enabled).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_content(&self, server: &str, file_name: &str) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        let _hold = self.hold(record.id).await?;
        let location = self.locate(&record, file_name).await?;
        Ok(self.content.remove(&location, file_name).await?)
    }

    pub(super) async fn hold(&self, id: Uuid) -> Result<Hold, ServerError> {
        let (_, hold) = self.claim(id, Session::hold)?;
        match self.shims.previous(id).await {
            Previous::Running(_) | Previous::Unreachable(_) => Err(ServerError::Running),
            Previous::None | Previous::Ended { .. } => Ok(hold),
        }
    }

    async fn fetch(
        &self,
        id: Uuid,
        location: &Location,
        target: &Target,
        mut request: InstallRequest,
    ) -> Result<InstallReport, ServerError> {
        let project_id = request.project_id.clone();
        if let Some(wanted) = &request.version_id {
            let versions = self
                .content
                .versions(&request.provider, &project_id, location.kind, target)
                .await?;
            if let Some(version) = versions
                .into_iter()
                .find(|version| version.id == *wanted || version.number == *wanted)
            {
                request.version_id = Some(version.id);
            }
        }
        let on_plan = |items: &[Planned]| {
            self.emit(ServerEvent::InstallPlanned {
                id,
                project_id: project_id.clone(),
                items: items.to_vec(),
            });
        };
        let mut last_emit: Option<Instant> = None;
        let on_progress = |progress: Progress| {
            let finished = progress.done_files == progress.total_files;
            if finished || last_emit.is_none_or(|at| at.elapsed() >= EMIT_INTERVAL) {
                last_emit = Some(Instant::now());
                self.emit(ServerEvent::InstallProgress {
                    id,
                    project_id: project_id.clone(),
                    done: progress.done_bytes,
                    total: progress.total_bytes,
                });
            }
        };
        Ok(self
            .content
            .install(location, target, &request, on_plan, on_progress)
            .await?)
    }

    async fn place(
        &self,
        record: &ServerRecord,
        kind: ContentKind,
        path: &Path,
    ) -> Result<Imported, ServerError> {
        let _hold = self.hold(record.id).await?;
        let location = self.location(record, kind).await?;
        Ok(self.content.add_file(&location, path).await?)
    }

    async fn locate(
        &self,
        record: &ServerRecord,
        file_name: &str,
    ) -> Result<Location, ServerError> {
        for &kind in self.support(record)?.kinds {
            let location = self.location(record, kind).await?;
            if self.content.contains(&location, file_name).await? {
                return Ok(location);
            }
        }
        Err(ContentError::NotFound(file_name.to_owned()).into())
    }

    async fn location(
        &self,
        record: &ServerRecord,
        kind: ContentKind,
    ) -> Result<Location, ServerError> {
        let root = self.dir(record.id);
        let location = if kind == ContentKind::DataPack {
            let level = self
                .properties
                .read(&root)
                .await?
                .get(LEVEL_KEY)
                .filter(|level| !level.is_empty())
                .unwrap_or_else(|| DEFAULT_LEVEL.to_owned());
            let world = fs::contained(Path::new(&level))
                .ok_or_else(|| ServerError::OutsideServer(PathBuf::from(level)))?;
            Location {
                kind,
                dir: root.join(world).join(DATA_PACKS),
            }
        } else {
            Folder { kind, world: None }.resolve(&root).await?
        };
        if is_inside(&root, &location.dir)
            .await
            .map_err(ServerError::io(&location.dir))?
        {
            Ok(location)
        } else {
            Err(ServerError::OutsideServer(location.dir))
        }
    }

    fn kinds(
        &self,
        record: &ServerRecord,
        requested: Option<ContentKind>,
    ) -> Result<Vec<ContentKind>, ServerError> {
        match requested {
            Some(_) => Ok(vec![self.kind(record, requested)?]),
            None => Ok(self.support(record)?.kinds.to_vec()),
        }
    }

    fn kind(
        &self,
        record: &ServerRecord,
        requested: Option<ContentKind>,
    ) -> Result<ContentKind, ServerError> {
        let kinds = self.support(record)?.kinds;
        match requested {
            Some(kind) if !kinds.contains(&kind) => Err(ContentError::LoaderUnsupported {
                loader: record.software.clone(),
                kind,
            }
            .into()),
            Some(kind) => Ok(kind),
            None => Ok(kinds[0]),
        }
    }

    fn target(&self, record: &ServerRecord) -> Result<Target, ServerError> {
        let loaders = self.support(record)?.loaders;
        Ok(Target::new(record.game_version.clone(), loaders))
    }

    fn support(&self, record: &ServerRecord) -> Result<ContentSupport, ServerError> {
        Ok(self.providers.get(&record.software)?.content())
    }
}

async fn finish<T: Send + 'static>(
    work: impl Future<Output = Result<T, ServerError>> + Send + 'static,
) -> Result<T, ServerError> {
    tokio::spawn(work)
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
}

async fn is_inside(root: &Path, dir: &Path) -> std::io::Result<bool> {
    let root = fs::canonical(root).await?;
    for path in dir.ancestors() {
        match fs::canonical(path).await {
            Ok(found) => return Ok(found.starts_with(&root)),
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            Err(_) if tokio::fs::symlink_metadata(path).await.is_ok() => return Ok(false),
            Err(_) => {}
        }
    }
    Ok(false)
}
