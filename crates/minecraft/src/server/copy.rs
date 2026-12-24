use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::Utc;
use db::daemon::ServerRecord;
use db::{Json, Repository};
use uuid::Uuid;

use super::backups::saved;
use super::manager::REMOVED;
use super::run::{cancelled, conclude, detached};
use super::session::{Copying, Requests, Session};
use super::{Ports, Server, ServerError, ServerManager, Stage};
use crate::core::{fs, tree};

pub(super) const COPYING: &str = ".copying";

pub(super) struct Draft {
    pub server: Server,
    pub session: Arc<Session>,
    pub requests: Requests,
}

pub(super) type OnBytes<'a> = dyn FnMut(u64) -> io::Result<()> + 'a;

impl ServerManager {
    #[tracing::instrument(skip(self))]
    pub async fn duplicate(
        self: &Arc<Self>,
        server: &str,
        name: &str,
        tasks: bool,
    ) -> Result<Server, ServerError> {
        let source = self.find(server).await?;
        let name = self.free_name(name).await?;
        let (_, copying) = self.claim(source.id, Session::copy)?;
        let manager = self.clone();
        detached(async move {
            let record = ServerRecord {
                id: Uuid::new_v4(),
                name,
                ports: Json(Ports::new()),
                icon: None,
                created_at: Utc::now(),
                ..source.clone()
            };
            let record = manager.enroll(record, Ports::new()).await?;
            let mut draft = manager.draft(manager.describe(record)).await?;
            let copied = manager.copy_from(&source, tasks, copying, &mut draft).await;
            if let Err(error) = copied {
                manager.abandon(draft, &error).await;
                return Err(error);
            }
            conclude(&draft.session, Ok("Server copied"));
            tracing::info!(id = %draft.server.id, source = %source.id, "server duplicated");
            Ok(manager.describe(manager.record(draft.server.id).await?))
        })
        .await
    }

    async fn copy_from(
        self: &Arc<Self>,
        source: &ServerRecord,
        tasks: bool,
        copying: Copying,
        draft: &mut Draft,
    ) -> Result<(), ServerError> {
        let profile = self.providers.get(&source.software)?.profile();
        let running = copying.is_live().then(|| copying.session().clone());
        let copy = self.copy_files(source.id, copying, draft);
        let skipped = match running {
            Some(session) => saved(&session, &profile.commands, copy).await??,
            None => copy.await?,
        };
        if !skipped.is_empty() {
            let names: Vec<_> = skipped
                .iter()
                .map(|path| path.display().to_string())
                .collect();
            draft.session.note(format!(
                "Copied without what could not be read: {}",
                names.join(", ")
            ));
        }
        let id = draft.server.id;
        self.keep(id).await?;
        let pack = self.db.servers().pack(&source.id).await?;
        self.db.servers().set_pack(&id, pack.as_deref()).await?;
        self.db.content_sources().copy(source.id, id).await?;
        self.copy_icon(source, id).await?;
        if tasks {
            self.copy_tasks(source.id, id).await?;
        }
        Ok(())
    }

    async fn copy_files(
        self: &Arc<Self>,
        source: Uuid,
        copying: Copying,
        draft: &mut Draft,
    ) -> Result<Vec<PathBuf>, ServerError> {
        let dir = self.dir(source);
        let from = dir.clone();
        let walked = fs::blocking(move || tree::walk(&from))
            .await
            .map_err(ServerError::io(&dir))?;
        self.ensure_space(&self.root, walked.total).await?;
        let (from, total) = (dir.clone(), walked.total);
        self.fill(draft, &dir, (0, total), move |into, on_bytes| {
            tree::copy(&from, &walked, into, copying.is_live(), |bytes| {
                if copying.is_interrupted() {
                    return Err(ErrorKind::Interrupted.into());
                }
                on_bytes(bytes)
            })
        })
        .await
    }

    pub(super) async fn draft(&self, server: Server) -> Result<Draft, ServerError> {
        let staged = self.staged(server.id);
        let begun = match tokio::fs::create_dir_all(&staged).await {
            Ok(()) => self.claim(server.id, Session::install),
            Err(error) => Err(ServerError::io(&staged)(error)),
        };
        match begun {
            Ok((session, requests)) => {
                session.stage(Stage::Copying { done: 0, total: 0 });
                Ok(Draft {
                    server,
                    session,
                    requests,
                })
            }
            Err(error) => {
                self.discard_copy(server.id).await;
                Err(error)
            }
        }
    }

    pub(super) async fn fill<T: Send + 'static>(
        self: &Arc<Self>,
        draft: &mut Draft,
        origin: &Path,
        (mut done, total): (u64, u64),
        work: impl FnOnce(&Path, &mut OnBytes<'_>) -> io::Result<T> + Send + 'static,
    ) -> Result<T, ServerError> {
        let halted = Arc::new(AtomicBool::new(false));
        let (manager, session, halt) = (self.clone(), draft.session.clone(), halted.clone());
        let into = self.staged(draft.server.id);
        let work = fs::blocking(move || {
            work(&into, &mut |bytes| {
                if halt.load(Ordering::Relaxed) || manager.is_closing() {
                    return Err(ErrorKind::Interrupted.into());
                }
                done += bytes;
                session.stage(Stage::Copying { done, total });
                Ok(())
            })
        });
        let mut work = std::pin::pin!(work);
        let filled = tokio::select! {
            filled = &mut work => filled,
            () = cancelled(&mut draft.requests) => {
                halted.store(true, Ordering::Relaxed);
                work.await.and(Err(ErrorKind::Interrupted.into()))
            }
        };
        filled.map_err(|error| match error.kind() {
            ErrorKind::Interrupted => ServerError::CopyInterrupted,
            _ => ServerError::io(origin)(error),
        })
    }

    pub(super) async fn keep(&self, id: Uuid) -> Result<(), ServerError> {
        let dir = self.dir(id);
        let trash = self.root.join(format!("{id}{REMOVED}"));
        fs::commit(&self.staged(id), &dir, &trash)
            .await
            .map_err(ServerError::io(&dir))
    }

    pub(super) async fn abandon(&self, draft: Draft, error: &ServerError) {
        self.discard_copy(draft.server.id).await;
        conclude(&draft.session, Err(error));
    }

    pub(super) async fn discard_copy(&self, id: Uuid) {
        let staged = self.staged(id);
        fs::discard(&staged).await;
        if let Err(error) = tokio::fs::create_dir_all(&staged).await {
            tracing::warn!(%id, %error, "cannot mark an unfinished server");
        }
        fs::discard(&self.dir(id)).await;
        if let Err(error) = self.db.servers().delete(&id).await {
            tracing::error!(%id, %error, "cannot remove an unfinished server");
            return;
        }
        fs::discard(&staged).await;
        self.forget(id);
    }

    fn staged(&self, id: Uuid) -> PathBuf {
        self.root.join(format!("{id}{COPYING}"))
    }
}
