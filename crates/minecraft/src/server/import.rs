use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::fs::File;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

use super::copy::Draft;
use super::run::{cancelled, detached};
use super::{NewServer, Ports, Server, ServerError, ServerManager, Stage};
use crate::core::{fs, tree};

const ARCHIVE: &str = "server.zip";
const CHUNK: usize = 256 * 1024;

#[derive(Debug, Clone)]
pub struct ImportedServer {
    pub name: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub port: Option<u16>,
    pub memory_max: Option<u32>,
    pub eula: bool,
    pub root: PathBuf,
    pub size: u64,
}

impl ServerManager {
    #[tracing::instrument(skip_all, fields(name = %new.name))]
    pub async fn import_server(
        self: &Arc<Self>,
        new: ImportedServer,
        file: impl AsyncRead + Send + Unpin + 'static,
    ) -> Result<Server, ServerError> {
        let manager = self.clone();
        detached(async move {
            let staging = manager.content.staging("import");
            let imported = manager.import(new, file, &staging).await;
            fs::discard(&staging).await;
            imported
        })
        .await
    }

    async fn import(
        self: &Arc<Self>,
        new: ImportedServer,
        file: impl AsyncRead + Unpin,
        staging: &Path,
    ) -> Result<Server, ServerError> {
        for dir in [staging, &self.root] {
            tokio::fs::create_dir_all(dir)
                .await
                .map_err(ServerError::io(dir))?;
        }
        self.ensure_space(staging, new.size).await?;

        let archive = staging.join(ARCHIVE);
        let root = new.root.clone();
        let size = new.size;
        let mut draft = self.draft_import(new).await?;
        let imported = async {
            receive(file, &archive, size, &mut draft).await?;
            self.unpack_files(&mut draft, &archive, root).await
        }
        .await;
        if let Err(error) = imported {
            self.abandon(draft, &error).await;
            return Err(error);
        }
        let server = Server {
            status: draft.session.status(),
            ..draft.server
        };
        self.spawn_install(server.id, draft.session, draft.requests, None);
        Ok(server)
    }

    async fn draft_import(&self, new: ImportedServer) -> Result<Draft, ServerError> {
        let (software, game) = (&new.software, &new.game_version);
        let wanted = new.software_version;
        let software_version = match self.providers.choose(software, game, wanted).await {
            Err(ServerError::UnknownSoftwareVersion { .. }) => None,
            chosen => chosen?,
        };
        let ports = self.main_port(software, new.port)?;
        let server = self
            .create(NewServer {
                name: new.name,
                software: new.software,
                software_version,
                game_version: new.game_version,
                ports,
                memory_max: new.memory_max,
                jvm_args: Vec::new(),
                eula: new.eula,
            })
            .await?;
        self.draft(server).await
    }

    pub(super) fn main_port(
        &self,
        software: &str,
        port: Option<u16>,
    ) -> Result<Ports, ServerError> {
        let main = self.providers.get(software)?.profile().ports.first();
        Ok(main
            .zip(port)
            .map(|(spec, port)| (spec.name.to_owned(), port))
            .into_iter()
            .collect())
    }

    async fn unpack_files(
        self: &Arc<Self>,
        draft: &mut Draft,
        archive: &Path,
        root: PathBuf,
    ) -> Result<(), ServerError> {
        let (source, prefix) = (archive.to_path_buf(), root.clone());
        let size = fs::blocking(move || tree::packed_size(&source, &prefix))
            .await
            .map_err(ServerError::io(archive))?;
        if size == 0 {
            return Err(ServerError::NoServerFiles);
        }
        self.ensure_space(&self.root, size).await?;
        let source = archive.to_path_buf();
        self.fill(draft, archive, (size, size * 2), move |into, on_bytes| {
            tree::unpack(&source, &root, into, on_bytes)
        })
        .await?;
        self.keep(draft.server.id).await
    }
}

async fn receive(
    mut from: impl AsyncRead + Unpin,
    path: &Path,
    size: u64,
    draft: &mut Draft,
) -> Result<(), ServerError> {
    let failed = |error| ServerError::io(path)(error);
    let mut file = File::create(path).await.map_err(failed)?;
    let mut chunk = Vec::with_capacity(CHUNK);
    let mut done = 0;
    loop {
        let read = tokio::select! {
            read = from.read_buf(&mut chunk) => read,
            () = cancelled(&mut draft.requests) => return Err(ServerError::CopyInterrupted),
        };
        if read.map_err(failed)? == 0 {
            return file.flush().await.map_err(failed);
        }
        done += chunk.len() as u64;
        file.write_all(&chunk).await.map_err(failed)?;
        chunk.clear();
        let total = size.max(done) * 2;
        draft.session.stage(Stage::Copying { done, total });
    }
}
