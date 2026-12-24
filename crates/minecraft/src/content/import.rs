use std::path::Path;
use ts_rs::TS;

use super::files::{LocalFile, copy_in, display_name, scan};
use super::formats::{classify, classify_jar};
use super::hash::HashedFile;
use super::install::replace;
use super::worlds::{DIMENSIONS, saves};
use super::{Content, ContentError, ContentKind, Folder, Location, Source};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub file_name: String,
    pub kind: ContentKind,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub name: String,
    pub kind: ContentKind,
    pub source: Option<Source>,
}

impl Content {
    #[tracing::instrument(skip(self, mod_manifests))]
    pub async fn inspect(
        &self,
        path: &Path,
        mod_manifests: &[&'static str],
        world: Option<&str>,
    ) -> Result<Inspection, ContentError> {
        let file_name = file_name(path)?;
        let (_, sources) = self.recognize(path, None).await?;
        let kind = match sources.first() {
            Some(source) => {
                self.project(&source.provider, &source.project_id)
                    .await?
                    .kind
            }
            None => classify(path, mod_manifests, world.is_some())
                .await?
                .ok_or_else(|| ContentError::UnsupportedFile(file_name.clone()))?,
        };
        if kind == ContentKind::Modpack {
            return Err(ContentError::UnsupportedFile(file_name));
        }
        tracing::debug!(%kind, recognized = !sources.is_empty(), "content file inspected");
        Ok(Inspection {
            file_name,
            kind,
            sources,
        })
    }

    pub(crate) async fn server_kind(
        &self,
        path: &Path,
        accepted: &[ContentKind],
        mod_manifests: &[&'static str],
    ) -> Result<ContentKind, ContentError> {
        let name = file_name(path)?;
        let expected = accepted
            .iter()
            .copied()
            .find(|kind| kind.accepts(&name, false));
        let found = match expected {
            Some(kind) if kind.needs_loader() => classify_jar(path, kind, mod_manifests).await?,
            Some(_) => classify(path, &[], true).await?,
            None => None,
        };
        found
            .filter(|kind| *kind == ContentKind::World || accepted.contains(kind))
            .ok_or(ContentError::UnsupportedFile(name))
    }

    #[tracing::instrument(skip(self, root, inspection), fields(kind = %inspection.kind))]
    pub async fn import(
        &self,
        owner: Uuid,
        root: &Path,
        path: &Path,
        inspection: &Inspection,
        world: Option<&str>,
    ) -> Result<Imported, ContentError> {
        let kind = inspection.kind;
        if kind == ContentKind::World {
            let title = inspection.sources.first().map_or_else(
                || display_name(&inspection.file_name),
                |source| source.title.clone(),
            );
            let name = self.unpack_world(&saves(root), path, &title, &[]).await?;
            return Ok(Imported {
                name,
                kind,
                source: inspection.sources.first().cloned(),
            });
        }
        let folder = Folder {
            kind,
            world: world.map(str::to_owned),
        };
        let location = folder.resolve(owner, root).await?;
        self.place(&location, path, &inspection.sources).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn add_file(
        &self,
        location: &Location,
        path: &Path,
    ) -> Result<Imported, ContentError> {
        if location.kind == ContentKind::World {
            let title = display_name(&file_name(path)?);
            return Ok(Imported {
                name: self
                    .unpack_world(&location.dir, path, &title, &DIMENSIONS)
                    .await?,
                kind: location.kind,
                source: None,
            });
        }
        let (_, sources) = self.recognize(path, Some(location.kind)).await?;
        self.place(location, path, &sources).await
    }

    pub(super) async fn recognize(
        &self,
        path: &Path,
        kind: Option<ContentKind>,
    ) -> Result<(String, Vec<Source>), ContentError> {
        let file_name = file_name(path)?;
        let metadata = tokio::fs::metadata(path)
            .await
            .map_err(ContentError::io(path))?;
        if !metadata.is_file() {
            return Err(ContentError::UnsupportedFile(file_name));
        }
        let hashed = HashedFile::read(path.to_path_buf()).await?;
        let local = LocalFile {
            file_name,
            enabled: true,
            size: metadata.len(),
            hashed: Some(hashed.clone()),
        };
        let sources = self
            .identify(std::slice::from_ref(&local), kind)
            .await
            .remove(&hashed.key);
        Ok((hashed.key, sources.unwrap_or_default()))
    }

    async fn place(
        &self,
        location: &Location,
        path: &Path,
        sources: &[Source],
    ) -> Result<Imported, ContentError> {
        let Location { kind, dir, .. } = location;
        let local = scan(dir, *kind).await?;
        let matches = self.identify(&local, Some(*kind)).await;
        let file_name = copy_in(dir, *kind, path).await?;
        let replaced = |old: &Source| {
            sources
                .iter()
                .any(|new| new.provider == old.provider && new.project_id == old.project_id)
        };
        replace(dir, &local, &matches, replaced, &file_name).await?;
        let source = sources.first().cloned();
        tracing::info!(file = %file_name, recognized = source.is_some(), "content file imported");
        Ok(Imported {
            name: source
                .as_ref()
                .map_or_else(|| display_name(&file_name), |source| source.title.clone()),
            kind: *kind,
            source,
        })
    }
}

fn file_name(path: &Path) -> Result<String, ContentError> {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| ContentError::InvalidName(path.display().to_string()))
}
