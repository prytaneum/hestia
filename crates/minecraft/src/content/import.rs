use std::path::Path;
use ts_rs::TS;

use super::files::{LocalFile, copy_in, display_name, hash_file, scan};
use super::formats::classify;
use super::install::replace;
use super::worlds::saves;
use super::{Content, ContentError, ContentKind, Folder, Location, Source};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub file_name: String,
    pub kind: ContentKind,
    pub source: Option<Source>,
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
        let (file_name, source) = self.recognize(path).await?;
        let kind = match &source {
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
        tracing::debug!(%kind, recognized = source.is_some(), "content file inspected");
        Ok(Inspection {
            file_name,
            kind,
            source,
        })
    }

    #[tracing::instrument(skip(self, root, inspection), fields(kind = %inspection.kind))]
    pub async fn import(
        &self,
        root: &Path,
        path: &Path,
        inspection: &Inspection,
        world: Option<&str>,
    ) -> Result<Imported, ContentError> {
        let kind = inspection.kind;
        if kind == ContentKind::World {
            let title = inspection.source.as_ref().map_or_else(
                || display_name(&inspection.file_name),
                |source| source.title.clone(),
            );
            let name = self.unpack_world(&saves(root), path, &title, &[]).await?;
            return Ok(Imported {
                name,
                kind,
                source: inspection.source.clone(),
            });
        }
        let folder = Folder {
            kind,
            world: world.map(str::to_owned),
        };
        let location = folder.resolve(root).await?;
        self.place(&location, path, inspection.source.clone()).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn add_file(
        &self,
        location: &Location,
        path: &Path,
    ) -> Result<Imported, ContentError> {
        let (_, source) = self.recognize(path).await?;
        self.place(location, path, source).await
    }

    async fn recognize(&self, path: &Path) -> Result<(String, Option<Source>), ContentError> {
        let file_name = file_name(path)?;
        let metadata = tokio::fs::metadata(path)
            .await
            .map_err(ContentError::io(path))?;
        if !metadata.is_file() {
            return Err(ContentError::UnsupportedFile(file_name));
        }
        let hashes = hash_file(path).await?;
        let local = LocalFile {
            file_name: file_name.clone(),
            enabled: true,
            size: metadata.len(),
            hashes: Some(hashes.clone()),
        };
        let source = self
            .identify(std::slice::from_ref(&local))
            .await
            .remove(&hashes.sha1);
        Ok((file_name, source))
    }

    async fn place(
        &self,
        location: &Location,
        path: &Path,
        source: Option<Source>,
    ) -> Result<Imported, ContentError> {
        let Location { kind, dir } = location;
        let local = scan(dir, *kind).await?;
        let sources = self.identify(&local).await;
        let file_name = copy_in(dir, *kind, path).await?;
        if let Some(source) = &source {
            replace(
                dir,
                &local,
                &sources,
                &source.provider,
                &source.project_id,
                &file_name,
            )
            .await?;
        }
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
