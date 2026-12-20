use std::path::Path;

use super::files::{LocalFile, copy_in, display_name, hash_file, scan};
use super::formats::classify;
use super::install::replace;
use super::{Content, ContentError, ContentKind, Folder, Source};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub file_name: String,
    pub kind: ContentKind,
    pub source: Option<Source>,
}

#[derive(Debug, Clone, Serialize)]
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
        let titled = |fallback: String| {
            inspection
                .source
                .as_ref()
                .map_or(fallback, |source| source.title.clone())
        };
        if kind == ContentKind::World {
            let stem = display_name(&inspection.file_name);
            let name = self.unpack_world(root, path, &titled(stem)).await?;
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
        let dir = folder.resolve(root).await?;
        let local = scan(&dir, kind).await?;
        let sources = self.identify(&local).await;
        let file_name = copy_in(&dir, kind, path).await?;
        if let Some(source) = &inspection.source {
            replace(
                &dir,
                &local,
                &sources,
                &source.provider,
                &source.project_id,
                &file_name,
            )
            .await?;
        }
        tracing::info!(file = %file_name, recognized = inspection.source.is_some(), "content file imported");
        Ok(Imported {
            name: titled(display_name(&file_name)),
            kind,
            source: inspection.source.clone(),
        })
    }
}

fn file_name(path: &Path) -> Result<String, ContentError> {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| ContentError::InvalidName(path.display().to_string()))
}
