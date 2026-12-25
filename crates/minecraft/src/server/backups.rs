use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use db::daemon::{BackupContents, BackupServer, ServerRecord};
use db::{Json, Repository};
use tokio::fs::File;
use uuid::Uuid;

use super::copy::COPYING;
use super::manager::{REMOVED, name_conflict};
use super::provider::Commands;
use super::run::{conclude, detached};
use super::session::{Copying, Session};
use super::shim::CommandOutcome;
use super::worlds::folders;
use super::{Backup, BackupKind, Ports, Server, ServerError, ServerEvent, ServerManager, Stage};
use crate::content::{ContentError, ContentKind, Folder};
use crate::core::archive::{Archived, archive, extract, listed, unpacked_size};
use crate::core::fs;

const RESTORED: &str = ".restored";
const PART: &str = "part";
const SAVE_TIMEOUT: Duration = Duration::from_secs(120);

impl ServerManager {
    pub async fn backups(&self, server: &str) -> Result<Vec<Backup>, ServerError> {
        let record = self.find(server).await?;
        Ok(self.db.backups().of(&record.id).await?)
    }

    pub async fn orphaned_backups(&self) -> Result<Vec<Backup>, ServerError> {
        Ok(self.db.backups().orphaned().await?)
    }

    pub async fn backup(&self, backup: &str) -> Result<Backup, ServerError> {
        let unknown = || ServerError::UnknownBackup(backup.to_owned());
        let id: Uuid = backup.parse().map_err(|_| unknown())?;
        self.db.backups().get(&id).await?.ok_or_else(unknown)
    }

    pub async fn backup_space(&self) -> Option<u64> {
        let existing = self.backups.ancestors().find(|path| path.is_dir())?;
        fs::available(existing).await.ok()
    }

    #[tracing::instrument(skip(self))]
    pub async fn back_up(self: &Arc<Self>, server: &str) -> Result<Backup, ServerError> {
        let record = self.find(server).await?;
        self.create_backup(record, BackupKind::Manual, None).await
    }

    pub(super) async fn create_backup(
        self: &Arc<Self>,
        server: ServerRecord,
        kind: BackupKind,
        task: Option<Uuid>,
    ) -> Result<Backup, ServerError> {
        let (_, copying) = self.claim(server.id, Session::copy)?;
        let manager = self.clone();
        detached(async move {
            manager
                .record_backup(server, kind, task, Some(copying))
                .await
        })
        .await
    }

    #[tracing::instrument(skip(self))]
    pub async fn restore_backup(self: &Arc<Self>, backup: &str) -> Result<Server, ServerError> {
        let backup = self.finished(backup).await?;
        let server = self.record(backup.server_id).await?;
        let (_, copying) = self.claim(server.id, Session::copy)?;
        let manager = self.clone();
        detached(async move { manager.replace(server, backup, copying).await }).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn create_from_backup(
        self: &Arc<Self>,
        backup: &str,
        name: &str,
    ) -> Result<Server, ServerError> {
        let backup = self.finished(backup).await?;
        let name = self.free_name(name).await?;
        let manager = self.clone();
        detached(async move { manager.recreate(backup, name).await }).await
    }

    pub async fn open_backup(&self, backup: &str) -> Result<(File, u64), ServerError> {
        let backup = self.finished(backup).await?;
        let path = self.backup_file(&backup);
        let failed = |error| ServerError::io(&path)(error);
        let file = File::open(&path).await.map_err(failed)?;
        let size = file.metadata().await.map_err(failed)?.len();
        Ok((file, size))
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_backup(&self, backup: &str) -> Result<(), ServerError> {
        let backup = self.backup(backup).await?;
        if backup.size.is_none() && backup.error.is_none() {
            return Err(ServerError::Busy);
        }
        self.discard_backup(&backup).await
    }

    pub(super) async fn discard_backup(&self, backup: &Backup) -> Result<(), ServerError> {
        let path = self.backup_file(backup);
        match tokio::fs::remove_file(&path).await {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(ServerError::io(&path)(error));
            }
            _ => {}
        }
        self.db.backups().delete(&backup.id).await?;
        if let Some(dir) = path.parent() {
            let _ = tokio::fs::remove_dir(dir).await;
        }
        tracing::info!(id = %backup.id, "backup removed");
        self.emit(ServerEvent::Backups {
            id: backup.server_id,
        });
        Ok(())
    }

    pub(super) async fn prune(
        &self,
        server: Uuid,
        task: Uuid,
        keep: u32,
    ) -> Result<(), ServerError> {
        let keep = usize::try_from(keep).unwrap_or(usize::MAX);
        let (finished, failed): (Vec<_>, Vec<_>) = self
            .db
            .backups()
            .automatic(&server, &task)
            .await?
            .into_iter()
            .partition(|backup| backup.error.is_none());
        for backup in finished.iter().skip(keep).chain(failed.iter().skip(keep)) {
            self.discard_backup(backup).await?;
        }
        Ok(())
    }

    pub(super) async fn is_backed_up(&self, server: Uuid) -> Result<bool, ServerError> {
        let backups = self.db.backups().of(&server).await?;
        let Some(last) = backups.iter().find(|backup| backup.size.is_some()) else {
            return Ok(false);
        };
        let usage = fs::usage(&self.dir(server)).await;
        Ok(usage
            .modified
            .is_some_and(|modified| DateTime::<Utc>::from(modified) < last.created_at))
    }

    pub(super) async fn recover_backups(self: &Arc<Self>) -> Result<(), ServerError> {
        for mut backup in self.db.backups().unfinished().await? {
            tracing::warn!(id = %backup.id, "hestiad ended during this backup");
            let _ = tokio::fs::remove_file(self.backup_file(&backup).with_extension(PART)).await;
            backup.error = Some(Json(ErrorPayload::of(&ServerError::BackupInterrupted)));
            self.db.backups().update(&backup).await?;
            if let Some(task) = backup.task_id {
                self.db.tasks().set_next(&task, Some(Utc::now())).await?;
            }
            let manager = self.clone();
            tokio::spawn(async move {
                let session = manager.session(backup.server_id);
                session.calm().await;
                if let Ok(provider) = manager.providers.get(&backup.server.software) {
                    let _ = session.command(provider.profile().commands.resume_saving.to_owned());
                }
            });
        }
        Ok(())
    }

    pub(super) async fn recover_dirs(&self) {
        let Ok(mut entries) = tokio::fs::read_dir(&self.root).await else {
            return;
        };
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(id) = name.strip_suffix(REMOVED)
                && let Ok(id) = id.parse()
                && !self.dir(id).exists()
                && self.record(id).await.is_ok()
            {
                if let Err(error) = fs::rename(&entry.path(), &self.dir(id)).await {
                    tracing::error!(%id, %error, "cannot put the server directory back");
                }
            } else if let Some(id) = name.strip_suffix(COPYING)
                && let Ok(id) = id.parse()
            {
                tracing::warn!(%id, "hestiad ended while this server was being copied");
                self.discard_copy(id).await;
            } else if name.ends_with(REMOVED) || name.ends_with(RESTORED) {
                fs::discard(&entry.path()).await;
            }
        }
    }

    async fn record_backup(
        self: &Arc<Self>,
        server: ServerRecord,
        kind: BackupKind,
        task: Option<Uuid>,
        copying: Option<Copying>,
    ) -> Result<Backup, ServerError> {
        let session = self.session(server.id);
        let sources = self.db.content_sources().of(server.id).await?;
        let mut backup = Backup {
            id: Uuid::new_v4(),
            server_id: server.id,
            task_id: task,
            kind,
            pack: self.db.servers().pack(&server.id).await?,
            server: Json(BackupServer::new(server, sources)),
            size: None,
            error: None,
            contents: Json(BackupContents::default()),
            skipped: Json(Vec::new()),
            created_at: Utc::now(),
        };
        self.db.backups().insert(&backup).await?;
        self.emit(ServerEvent::Backups {
            id: backup.server_id,
        });

        let written = self
            .write_backup(&mut backup, &session, copying.map(Arc::new))
            .await;
        match &written {
            Ok(()) if backup.skipped.is_empty() => session.note("Backup finished"),
            Ok(()) => session.note(format!(
                "Backup finished without what could not be read: {}",
                listed(&backup.skipped)
            )),
            Err(_) if self.is_closing() => return written.map(|()| backup),
            Err(error) => {
                tracing::warn!(id = %backup.id, %error, "backup failed");
                session.note(format!("Backup failed: {error}"));
                backup.error = Some(Json(ErrorPayload::of(error)));
            }
        }
        self.db.backups().update(&backup).await?;
        self.emit(ServerEvent::Backups {
            id: backup.server_id,
        });
        written.map(|()| backup)
    }

    async fn write_backup(
        self: &Arc<Self>,
        backup: &mut Backup,
        session: &Session,
        copying: Option<Arc<Copying>>,
    ) -> Result<(), ServerError> {
        let profile = self.providers.get(&backup.server.software)?.profile();
        let dir = self.dir(backup.server_id);
        let path = self.backup_file(backup);
        let part = path.with_extension(PART);
        if let Some(folder) = path.parent() {
            tokio::fs::create_dir_all(folder)
                .await
                .map_err(ServerError::io(folder))?;
            self.ensure_space(folder, fs::usage(&dir).await.size)
                .await?;
        }

        let live = copying.as_ref().is_some_and(|copying| copying.is_live());
        let packing = self.pack_dir(&dir, &part, profile.kinds, copying);
        let archived = if live {
            saved(session, &profile.commands, packing).await?
        } else {
            packing.await
        };

        let stored = match archived {
            Ok((contents, skipped, size)) => {
                backup.contents = Json(contents);
                backup.skipped = Json(skipped);
                backup.size = Some(size);
                fs::rename(&part, &path)
                    .await
                    .map_err(ServerError::io(&path))
            }
            Err(error) => Err(error),
        };
        if stored.is_err() {
            backup.size = None;
            let _ = tokio::fs::remove_file(&part).await;
        }
        stored
    }

    async fn pack_dir(
        self: &Arc<Self>,
        dir: &Path,
        part: &Path,
        kinds: &[ContentKind],
        copying: Option<Arc<Copying>>,
    ) -> Result<(BackupContents, Vec<String>, i64), ServerError> {
        let worlds = self.world_dirs(dir).await;
        let content = content_dirs(dir, kinds).await;
        let (manager, base, into) = (self.clone(), dir.to_path_buf(), part.to_path_buf());
        fs::blocking(move || {
            let is_interrupted = || {
                manager.is_closing()
                    || copying
                        .as_ref()
                        .is_some_and(|copying| copying.is_interrupted())
            };
            let mut sizes = BackupContents::default();
            let mut interrupted = false;
            let packed = std::fs::File::create(&into).and_then(|file| {
                let Archived { file, skipped } = archive(
                    &base,
                    std::slice::from_ref(&base),
                    file,
                    &mut |path, bytes| {
                        let size = if worlds.iter().any(|world| path.starts_with(world)) {
                            &mut sizes.worlds
                        } else if content.iter().any(|folder| path.starts_with(folder)) {
                            &mut sizes.content
                        } else {
                            &mut sizes.other
                        };
                        *size += bytes;
                        interrupted = is_interrupted();
                        if interrupted {
                            return Err(io::Error::from(ErrorKind::Interrupted));
                        }
                        Ok(())
                    },
                )?;
                file.sync_all()?;
                Ok((skipped, file.metadata()?.len()))
            });
            if interrupted || is_interrupted() {
                return Err(ServerError::BackupInterrupted);
            }
            let (skipped, size) = packed.map_err(ServerError::io(&into))?;
            Ok((sizes, skipped, i64::try_from(size).unwrap_or(i64::MAX)))
        })
        .await
    }

    async fn replace(
        self: &Arc<Self>,
        server: ServerRecord,
        backup: Backup,
        copying: Copying,
    ) -> Result<Server, ServerError> {
        let session = copying.session().clone();
        let staged = self.unpack_backup(&backup, server.id).await?;
        if copying.is_live() {
            session.note("Stopping the server to restore a backup");
            session.suspend();
            session.settled().await;
        }
        let _requests = match copying.replace() {
            Ok(requests) => requests,
            Err(error) => {
                fs::discard(&staged).await;
                return Err(error);
            }
        };
        session.stage(Stage::Processing);

        let id = server.id;
        let restored = self.swap(server, &backup, &staged).await;
        fs::discard(&staged).await;
        conclude(&session, restored.as_ref().map(|()| "Backup restored"));
        let launched = if self.db.servers().should_run().await?.contains(&id) {
            self.launch(id).await
        } else {
            Ok(())
        };
        restored?;
        launched?;
        Ok(self.describe(self.record(id).await?))
    }

    async fn swap(
        self: &Arc<Self>,
        server: ServerRecord,
        backup: &Backup,
        staged: &Path,
    ) -> Result<(), ServerError> {
        let id = server.id;
        self.keep_icon(&server, staged).await;
        let kind = BackupKind::BeforeRestore;
        let saved = self.record_backup(server, kind, None, None).await?;
        if !saved.skipped.is_empty() {
            self.discard_backup(&saved).await?;
            return Err(ContentError::Unarchived(saved.skipped.0).into());
        }
        let dir = self.dir(id);
        let trash = self.root.join(format!("{id}{REMOVED}"));
        fs::commit(staged, &dir, &trash)
            .await
            .map_err(ServerError::io(&dir))?;
        {
            let _guard = self.editing.lock().await;
            let mut record = self.record(id).await?;
            record.software.clone_from(&backup.server.software);
            record
                .software_version
                .clone_from(&backup.server.software_version);
            record.game_version.clone_from(&backup.server.game_version);
            self.db.servers().update(&record).await?;
            self.db
                .servers()
                .set_pack(&id, backup.pack.as_deref())
                .await?;
        }
        for older in self.db.backups().of(&id).await? {
            if older.kind == kind && older.id != saved.id {
                self.discard_backup(&older).await?;
            }
        }
        tracing::info!(%id, backup = %backup.id, "backup restored");
        Ok(())
    }

    async fn recreate(&self, backup: Backup, name: String) -> Result<Server, ServerError> {
        let saved = backup.server.0.clone();
        let mut record = ServerRecord {
            id: Uuid::new_v4(),
            name,
            software: saved.software,
            software_version: saved.software_version,
            game_version: saved.game_version,
            ports: Json(Ports::new()),
            memory_max: saved.memory_max,
            jvm_args: Json(saved.jvm_args),
            java: saved.java,
            restart_on_crash: saved.restart_on_crash,
            icon: None,
            created_at: Utc::now(),
        };
        let staged = self.unpack_backup(&backup, record.id).await?;
        let created = async {
            let _guard = self.editing.lock().await;
            record.ports = Json(self.assign_ports(&record, Ports::new()).await?);
            let dir = self.dir(record.id);
            fs::rename(&staged, &dir)
                .await
                .map_err(ServerError::io(&dir))?;
            if let Err(error) = self.db.servers().insert(&record).await {
                fs::discard(&dir).await;
                return Err(name_conflict(error, record.name.clone()));
            }
            self.db
                .servers()
                .set_pack(&record.id, backup.pack.as_deref())
                .await?;
            self.db
                .content_sources()
                .set_all(record.id, &saved.content_sources)
                .await?;
            Ok(())
        }
        .await;
        fs::discard(&staged).await;
        created?;
        tracing::info!(id = %record.id, backup = %backup.id, "server created from a backup");
        Ok(self.describe(record))
    }

    async fn unpack_backup(&self, backup: &Backup, server: Uuid) -> Result<PathBuf, ServerError> {
        let source = self.backup_file(backup);
        let staged = self.root.join(format!("{server}{RESTORED}"));
        tokio::fs::create_dir_all(&self.root)
            .await
            .map_err(ServerError::io(&self.root))?;
        let archive = source.clone();
        let size = fs::blocking(move || unpacked_size(&archive))
            .await
            .map_err(ServerError::io(&source))?;
        self.ensure_space(&self.root, size).await?;
        fs::discard(&staged).await;
        let (archive, into) = (source.clone(), staged.clone());
        if let Err(error) = fs::blocking(move || extract(&archive, &into)).await {
            fs::discard(&staged).await;
            return Err(ServerError::io(&source)(error));
        }
        Ok(staged)
    }

    async fn finished(&self, backup: &str) -> Result<Backup, ServerError> {
        let found = self.backup(backup).await?;
        if found.size.is_some() && self.backup_file(&found).is_file() {
            Ok(found)
        } else {
            Err(ServerError::UnknownBackup(backup.to_owned()))
        }
    }

    pub(super) async fn ensure_space(&self, dir: &Path, needed: u64) -> Result<(), ServerError> {
        let available = fs::available(dir).await.map_err(ServerError::io(dir))?;
        if available < needed {
            tracing::warn!(dir = %dir.display(), needed, available, "not enough disk space");
            return Err(ServerError::NotEnoughSpace);
        }
        Ok(())
    }

    pub(super) async fn world_dirs(&self, dir: &Path) -> Vec<String> {
        let mut dirs = Vec::new();
        for world in self.worlds_at(dir).await.unwrap_or_default() {
            dirs.extend(folders(dir, &world.name).await.unwrap_or_default());
        }
        dirs
    }

    fn backup_file(&self, backup: &Backup) -> PathBuf {
        self.backups
            .join(backup.server_id.to_string())
            .join(format!("{}.zip", backup.id))
    }
}

pub(super) async fn saved<T>(
    session: &Session,
    commands: &Commands,
    copy: impl Future<Output = T>,
) -> Result<T, ServerError> {
    session.command(commands.pause_saving.to_owned())?;
    let save = session.execute(commands.save.to_owned(), commands.is_saved);
    match tokio::time::timeout(SAVE_TIMEOUT, save).await {
        Ok(Ok(CommandOutcome::Done)) => {}
        Ok(Ok(CommandOutcome::Refused(reason))) => session.note(format!(
            "The server could not save, copying it anyway: {reason}"
        )),
        Ok(Ok(CommandOutcome::Unknown)) => {
            session.note("This software cannot save on request, copying what it last saved");
        }
        _ => session.note("The server did not confirm the save, copying it anyway"),
    }
    let copied = copy.await;
    let _ = session.command(commands.resume_saving.to_owned());
    Ok(copied)
}

async fn content_dirs(dir: &Path, kinds: &[ContentKind]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for &kind in kinds {
        let folder = Folder { kind, world: None };
        if let Ok(found) = folder.dir(dir).await
            && let Ok(relative) = found.strip_prefix(dir)
        {
            dirs.push(relative.to_path_buf());
        }
    }
    dirs
}
