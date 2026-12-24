use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::download::Progress;
use common::pagination::{Page, Paginated};
use db::daemon::ServerRecord;
use tokio::io::AsyncRead;
use uuid::Uuid;

use super::files::{ensure_inside, relative};
use super::provider::SoftwareProfile;
use super::run::detached;
use super::session::{Hold, Session};
use super::shim::Previous;
use super::{ServerError, ServerEvent, ServerManager};
use crate::content::{
    Compatibility, ContentError, ContentFile, ContentKind, DATA_PACKS, Environment, Folder,
    Imported, InstallReport, InstallRequest, Location, Planned, Project, ProviderId, SearchQuery,
    Sort, Target, Update, base_name,
};

const EMIT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone)]
pub struct ServerContent {
    pub kind: ContentKind,
    pub folder: String,
    pub file: ContentFile,
}

#[derive(Debug, Clone)]
pub struct ContentSearch {
    pub provider: Option<ProviderId>,
    pub kind: Option<ContentKind>,
    pub text: String,
    pub page: Page,
}

#[derive(Debug, Clone)]
pub struct ContentRequest {
    pub provider: Option<ProviderId>,
    pub kind: Option<ContentKind>,
    pub project_id: String,
    pub version_id: Option<String>,
}

impl ServerManager {
    pub async fn content(
        &self,
        server: &str,
        kind: Option<ContentKind>,
    ) -> Result<Vec<ServerContent>, ServerError> {
        let record = self.find(server).await?;
        let root = self.dir(record.id);
        let mut files = Vec::new();
        for kind in self.kinds(&record, kind)? {
            let location = self.location(&record, kind).await?;
            let folder = location.dir.strip_prefix(&root).unwrap_or(&location.dir);
            let folder = folder.to_string_lossy().replace('\\', "/");
            let found = self.content.list(&location).await?;
            files.extend(found.into_iter().map(|file| ServerContent {
                kind,
                folder: folder.clone(),
                file,
            }));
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

    pub async fn content_compatibility(
        &self,
        server: &str,
        software: Option<&str>,
        game_version: String,
    ) -> Result<Vec<(ContentKind, ContentFile, Compatibility)>, ServerError> {
        let record = self.find(server).await?;
        let profile = self
            .providers
            .get(software.unwrap_or(&record.software))?
            .profile();
        let target = Target::new(game_version, profile.loaders);
        let mut checked = Vec::new();
        for kind in self.kinds(&record, None)? {
            let location = self.location(&record, kind).await?;
            let found = if profile.kinds.contains(&kind) {
                self.content.compatibility(&location, &target).await?
            } else {
                let mut files = self.content.list(&location).await?;
                files.retain(|file| file.enabled);
                files
                    .into_iter()
                    .map(|file| (file, Compatibility::Unsupported))
                    .collect()
            };
            checked.extend(
                found
                    .into_iter()
                    .map(|(file, compatibility)| (kind, file, compatibility)),
            );
        }
        Ok(checked)
    }

    pub async fn search_content(
        &self,
        server: &str,
        search: ContentSearch,
    ) -> Result<Paginated<Project>, ServerError> {
        let record = self.find(server).await?;
        let kind = self.kind(&record, search.kind)?;
        let query = SearchQuery {
            provider: self.content.provider(search.provider, kind)?,
            kinds: vec![kind],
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
        request: ContentRequest,
    ) -> Result<InstallReport, ServerError> {
        let record = self.find(server).await?;
        let kind = self.kind(&record, request.kind)?;
        let request = InstallRequest {
            provider: self.content.provider(request.provider, kind)?,
            project_id: request.project_id,
            version_id: request.version_id,
        };
        let target = self.target(&record)?;
        let hold = self.hold(record.id).await?;
        let manager = self.clone();
        detached(async move {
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
        drop(self.hold(record.id).await?);
        let received = self.content.receive(name, file).await?;
        let manager = self.clone();
        detached(async move {
            let imported = manager.place(&record, received.path()).await;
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

    pub(super) async fn remove_added(
        &self,
        record: &ServerRecord,
        pack: &[String],
    ) -> Result<(), ServerError> {
        let packed: HashSet<PathBuf> = pack
            .iter()
            .map(|path| PathBuf::from(base_name(&path.to_lowercase())))
            .collect();
        let root = self.dir(record.id);
        let kinds = self.profile(record)?.kinds.iter().copied();
        for kind in kinds.filter(|kind| kind.needs_loader()) {
            let location = self.location(record, kind).await?;
            let folder = location.dir.strip_prefix(&root).unwrap_or(&location.dir);
            for file in self.content.list(&location).await? {
                let name = file.file_name.to_lowercase();
                if !packed.contains(&folder.join(base_name(&name))) {
                    self.content.remove(&location, &file.file_name).await?;
                }
            }
        }
        Ok(())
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

    async fn place(&self, record: &ServerRecord, path: &Path) -> Result<Imported, ServerError> {
        let kinds = self.profile(record)?.kinds;
        let kind = self
            .content
            .server_kind(path, kinds, &self.mod_manifests)
            .await?;
        let _hold = self.hold(record.id).await?;
        let location = self.location(record, kind).await?;
        Ok(self.content.add_file(&location, path).await?)
    }

    async fn locate(
        &self,
        record: &ServerRecord,
        file_name: &str,
    ) -> Result<Location, ServerError> {
        for &kind in self.profile(record)?.kinds {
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
        let location = match kind {
            ContentKind::DataPack => Location {
                kind,
                dir: root
                    .join(relative(&self.level(&root).await?)?)
                    .join(DATA_PACKS),
            },
            ContentKind::World => Location {
                kind,
                dir: root.clone(),
            },
            _ => Folder { kind, world: None }.resolve(&root).await?,
        };
        ensure_inside(&root, &location.dir).await?;
        Ok(location)
    }

    fn kinds(
        &self,
        record: &ServerRecord,
        requested: Option<ContentKind>,
    ) -> Result<Vec<ContentKind>, ServerError> {
        match requested {
            Some(_) => Ok(vec![self.kind(record, requested)?]),
            None => Ok(self.profile(record)?.kinds.to_vec()),
        }
    }

    fn kind(
        &self,
        record: &ServerRecord,
        requested: Option<ContentKind>,
    ) -> Result<ContentKind, ServerError> {
        let kinds = self.profile(record)?.kinds;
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
        let loaders = self.profile(record)?.loaders;
        Ok(Target::new(record.game_version.clone(), loaders))
    }

    pub(super) fn profile(&self, record: &ServerRecord) -> Result<&SoftwareProfile, ServerError> {
        Ok(self.providers.get(&record.software)?.profile())
    }
}
