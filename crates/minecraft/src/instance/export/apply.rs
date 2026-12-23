use std::path::Path;

use common::fs::Walked;
use uuid::Uuid;

use super::archive::{self, part};
use super::context::{ExportContext, ExportRequest, Exported};
use super::{ExportFormat, ExportTree};
use crate::content::Content;
use crate::core::fs;
use crate::core::tree::walk;
use crate::instance::progress::Counter;
use crate::instance::{InstanceError, InstanceIcon, Instances, Stage};

impl Instances {
    pub fn export_formats(&self) -> Vec<ExportFormat> {
        self.exporters.formats()
    }

    pub async fn export_tree(&self, id: Uuid) -> Result<ExportTree, InstanceError> {
        self.get(id).await?;
        Ok(ExportTree::new(self.walk(id).await?.files))
    }

    pub fn check_export(&self, request: &ExportRequest) -> Result<(), InstanceError> {
        self.exporters.get(&request.format)?;
        match request.dest.parent() {
            Some(parent) if parent.is_dir() => Ok(()),
            _ => Err(InstanceError::io(&request.dest)(std::io::Error::from(
                std::io::ErrorKind::NotFound,
            ))),
        }
    }

    #[tracing::instrument(skip(self, content, request, on_stage), fields(format = %request.format))]
    pub async fn export(
        &self,
        id: Uuid,
        content: &Content,
        request: &ExportRequest,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<Exported, InstanceError> {
        on_stage(Stage::Resolving);
        let exporter = self.exporters.get(&request.format)?;
        let instance = self.get(id).await?;
        let root = self.paths.instance(id);
        let include: Vec<_> = request
            .include
            .iter()
            .filter_map(|path| fs::contained(Path::new(path)))
            .collect();
        let staged = part(&request.dest);
        let files: Vec<_> = self
            .walk(id)
            .await?
            .files
            .into_iter()
            .filter(|(path, _)| include.iter().any(|prefix| path.starts_with(prefix)))
            .filter(|(path, _)| {
                let absolute = root.join(path);
                absolute != request.dest && absolute != staged
            })
            .collect();
        let pack = self.pack(id).await?;
        let icon = match &instance.icon {
            Some(InstanceIcon::Image { key }) => {
                tokio::fs::read(self.paths.icon(id, *key)).await.ok()
            }
            _ => None,
        };
        let planned = exporter
            .plan(&ExportContext {
                instance: &instance,
                root: &root,
                files: &files,
                pack: pack.as_ref(),
                icon: icon.as_deref(),
                request,
                content,
            })
            .await?;
        let links_failed = planned.links_failed;
        let counter = Counter::default();
        counter.set_total(planned.total());
        let progress = counter.clone();
        let dest = request.dest.clone();
        let task = tokio::task::spawn_blocking(move || archive::write(&planned, &dest, &progress));
        counter
            .watch(
                task,
                |done, total| Stage::Exporting { done, total },
                &mut on_stage,
            )
            .await
            .map_err(InstanceError::io(&request.dest))?;
        tracing::info!(files = files.len(), "instance exported");
        Ok(Exported {
            path: request.dest.clone(),
            links_failed,
        })
    }

    async fn walk(&self, id: Uuid) -> Result<Walked, InstanceError> {
        let root = self.paths.instance(id);
        let source = root.clone();
        tokio::task::spawn_blocking(move || walk(&source))
            .await
            .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
            .map_err(InstanceError::io(&root))
    }
}
