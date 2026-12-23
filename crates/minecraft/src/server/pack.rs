use std::sync::Arc;

use db::Repository;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncRead;
use uuid::Uuid;

use super::run::detached;
use super::session::{Requests, Session};
use super::stored::{decode, encode};
use super::{NewPackServer, NewServer, Server, ServerError, ServerManager, Stage};
use crate::content::{
    Blocked, InstallRequest, PackArchive, PackManifest, Project, ProviderId, Version,
};
use crate::game::Side;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerPack {
    pub name: String,
    pub version: String,
    pub link: Option<PackLink>,
    pub blocked: Vec<Blocked>,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackLink {
    pub provider: ProviderId,
    pub project_id: String,
    pub version_id: String,
    pub icon_url: Option<String>,
    pub url: String,
}

pub(super) enum PackOrigin {
    Remote(InstallRequest),
    Fetched(PackArchive, Option<Box<Release>>),
}

type Release = (Project, Version);

impl ServerManager {
    pub async fn pack(&self, server: &str) -> Result<Option<ServerPack>, ServerError> {
        let record = self.find(server).await?;
        self.stored_pack(record.id).await
    }

    pub async fn pack_update(&self, server: &str) -> Result<Option<Version>, ServerError> {
        let Some(link) = self.pack(server).await?.and_then(|pack| pack.link) else {
            return Ok(None);
        };
        Ok(self
            .content
            .pack_update(&link.provider, &link.project_id, &link.version_id)
            .await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn install_pack(
        self: &Arc<Self>,
        server: &str,
        request: InstallRequest,
    ) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        drop(self.hold(record.id).await?);
        let (session, requests) = self.claim(record.id, Session::install)?;
        let origin = PackOrigin::Remote(request);
        self.spawn_install(record.id, session, requests, Some(origin));
        Ok(self.describe(record))
    }

    #[tracing::instrument(skip_all, fields(name = %new.name))]
    pub async fn create_from_pack(
        self: &Arc<Self>,
        new: NewPackServer,
    ) -> Result<Server, ServerError> {
        self.free_name(&new.name).await?;
        if !new.eula {
            return Err(ServerError::EulaNotAccepted);
        }
        let manager = self.clone();
        detached(async move {
            let (project, version) = manager.content.pack_version(&new.pack).await?;
            let archive = manager
                .content
                .download_pack(&project, &version, |_| {})
                .await?;
            match manager.create_for_pack(new, &archive).await {
                Ok((server, session, requests)) => {
                    let origin = PackOrigin::Fetched(archive, Some(Box::new((project, version))));
                    manager.spawn_install(server.id, session, requests, Some(origin));
                    Ok(server)
                }
                Err(error) => {
                    archive.discard().await;
                    Err(error)
                }
            }
        })
        .await
    }

    async fn create_for_pack(
        &self,
        new: NewPackServer,
        archive: &PackArchive,
    ) -> Result<(Server, Arc<Session>, Requests), ServerError> {
        let manifest = self.content.read_pack(archive.path(), Side::Server).await?;
        let software: &'static str = manifest.loader.into();
        let mut server = self
            .create(NewServer {
                name: new.name,
                software: software.to_owned(),
                software_version: manifest.loader_version,
                game_version: manifest.game_version,
                ports: new.ports,
                memory_max: new.memory_max,
                jvm_args: Vec::new(),
                eula: new.eula,
            })
            .await?;
        let (session, requests) = self.claim(server.id, Session::install)?;
        server.status = session.status();
        Ok((server, session, requests))
    }

    #[tracing::instrument(skip(self, file))]
    pub async fn import_pack(
        self: &Arc<Self>,
        server: &str,
        name: &str,
        file: impl AsyncRead + Unpin,
    ) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        drop(self.hold(record.id).await?);
        let archive = PackArchive::from(self.content.receive(name, file).await?);
        let claimed = async {
            self.content.read_pack(archive.path(), Side::Server).await?;
            drop(self.hold(record.id).await?);
            self.claim(record.id, Session::install)
        }
        .await;
        match claimed {
            Ok((session, requests)) => {
                let origin = PackOrigin::Fetched(archive, None);
                self.spawn_install(record.id, session, requests, Some(origin));
                Ok(self.describe(record))
            }
            Err(error) => {
                archive.discard().await;
                Err(error)
            }
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn unlink_pack(&self, server: &str) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        let _hold = self.hold(record.id).await?;
        Ok(self.db.servers().set_pack(&record.id, None).await?)
    }

    pub(super) async fn apply_pack(
        &self,
        id: Uuid,
        session: &Session,
        origin: PackOrigin,
    ) -> Result<(), ServerError> {
        let (archive, release) = match origin {
            PackOrigin::Remote(request) => {
                let (project, version) = self.content.pack_version(&request).await?;
                session.note(format!("Downloading {} {}", project.title, version.number));
                let archive = self
                    .content
                    .download_pack(&project, &version, |progress| {
                        session.stage(Stage::Downloading(progress));
                    })
                    .await?;
                (archive, Some((project, version)))
            }
            PackOrigin::Fetched(archive, release) => (archive, release.map(|release| *release)),
        };
        let applied = self.unpack(id, session, &archive, release).await;
        archive.discard().await;
        applied
    }

    async fn unpack(
        &self,
        id: Uuid,
        session: &Session,
        archive: &PackArchive,
        release: Option<Release>,
    ) -> Result<(), ServerError> {
        let content = &self.content;
        let manifest = content.read_pack(archive.path(), Side::Server).await?;
        self.retarget(id, &manifest).await?;

        let dir = self.dir(id);
        let previous = self
            .stored_pack(id)
            .await?
            .map(|pack| pack.files)
            .unwrap_or_default();
        let kept: Vec<_> = self.properties.read(&dir).await?.entries().collect();
        let applied = content
            .apply_pack(&dir, archive.path(), &manifest, &previous, |progress| {
                session.stage(Stage::Downloading(progress));
            })
            .await?;
        self.properties
            .edit(&dir, |properties| {
                for (key, value) in &kept {
                    properties.set(key, value);
                }
                !kept.is_empty()
            })
            .await?;
        if !applied.skipped.is_empty() {
            session.note(format!(
                "Skipped mods that only run on clients: {}",
                applied.skipped.join(", ")
            ));
        }
        for blocked in &applied.blocked {
            session.note(format!(
                "{} must be downloaded by hand from {}",
                blocked.name, blocked.url
            ));
        }

        let (name, version) = match &release {
            Some((project, version)) => (project.title.clone(), version.number.clone()),
            None => (manifest.name, manifest.version),
        };
        let pack = ServerPack {
            name,
            version,
            link: release.map(|(project, version)| PackLink {
                provider: project.provider,
                project_id: project.id,
                version_id: version.id,
                icon_url: project.icon_url,
                url: project.url,
            }),
            blocked: applied.blocked,
            files: applied.files,
        };
        self.db
            .servers()
            .set_pack(&id, Some(&encode(&pack)?))
            .await?;
        tracing::info!(%id, pack = %pack.name, "server modpack applied");
        Ok(())
    }

    async fn retarget(&self, id: Uuid, manifest: &PackManifest) -> Result<(), ServerError> {
        let software: &'static str = manifest.loader.into();
        let software_version = self
            .providers
            .choose(
                software,
                &manifest.game_version,
                manifest.loader_version.clone(),
            )
            .await?;
        let _guard = self.editing.lock().await;
        let mut record = self.record(id).await?;
        software.clone_into(&mut record.software);
        record.software_version = software_version;
        record.game_version.clone_from(&manifest.game_version);
        self.db.servers().update(&record).await?;
        Ok(())
    }

    pub(super) async fn stored_pack(&self, id: Uuid) -> Result<Option<ServerPack>, ServerError> {
        let stored = self.db.servers().pack(&id).await?;
        Ok(stored.and_then(|pack| {
            decode(&pack)
                .inspect_err(|error| tracing::warn!(%id, %error, "discarding invalid modpack"))
                .ok()
        }))
    }
}
