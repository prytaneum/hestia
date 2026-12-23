use std::path::Path;

use strum::IntoEnumIterator;
use uuid::Uuid;

use super::hestia::read_hestia;
use super::prism::read_archive;
use super::{Candidate, ImportFiles, ImportSource, RunsOn};
use crate::core::tree;
use crate::instance::progress::Counter;
use crate::instance::{
    Instance, InstanceError, InstanceUpdate, Instances, NewInstance, Stage, SyncKind,
};
use crate::loader::Loaders;

impl Instances {
    pub fn import_sources(&self) -> Vec<ImportSource> {
        self.importers.sources()
    }

    #[tracing::instrument(skip(self, loaders))]
    pub async fn import_candidates(
        &self,
        loaders: &Loaders,
        source: &str,
        root: &Path,
    ) -> Result<Vec<Candidate>, InstanceError> {
        let mut found = self.importers.get(source)?.scan(root, loaders).await?;
        found.sort_by_cached_key(|candidate| candidate.name.to_lowercase());
        Ok(found)
    }

    #[tracing::instrument(skip(self, loaders))]
    pub async fn create_from_import(
        &self,
        loaders: &Loaders,
        source: &str,
        root: &Path,
        folder: &str,
        runs_on: Option<RunsOn>,
    ) -> Result<(Instance, Candidate), InstanceError> {
        let mut candidate = self
            .import_candidates(loaders, source, root)
            .await?
            .into_iter()
            .find(|candidate| candidate.folder == folder)
            .ok_or_else(|| InstanceError::ImportNotFound(folder.to_owned()))?;
        if let Some(runs_on) = runs_on {
            candidate.game_version = Some(runs_on.game_version);
            candidate.loader = Some(runs_on.loader);
            candidate.loader_version = None;
        }
        Ok((self.adopt(loaders, &candidate).await?, candidate))
    }

    #[tracing::instrument(skip(self, loaders))]
    pub async fn create_from_archive(
        &self,
        loaders: &Loaders,
        path: &Path,
    ) -> Result<Option<(Instance, Candidate)>, InstanceError> {
        let candidate = match read_hestia(path).await? {
            Some(candidate) => candidate,
            None => match read_archive(path).await? {
                Some(candidate) => candidate,
                None => return Ok(None),
            },
        };
        Ok(Some((self.adopt(loaders, &candidate).await?, candidate)))
    }

    #[tracing::instrument(skip(self, candidate, on_stage), fields(name = %candidate.name))]
    pub async fn apply_import(
        &self,
        id: Uuid,
        candidate: &Candidate,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        let target = self.paths.instance(id);
        let counter = Counter::default();
        let files = candidate.files.clone();
        let origin = match &files {
            ImportFiles::Folder { path, .. } | ImportFiles::Archive { path, .. } => path.clone(),
        };
        let progress = counter.clone();
        let task = tokio::task::spawn_blocking(move || match files {
            ImportFiles::Folder { path, except } => progress.copy(&path, &except, &target),
            ImportFiles::Archive { path, prefix } => {
                progress.set_total(tree::packed_size(&path, &prefix)?);
                tree::unpack(&path, &prefix, &target, |bytes| {
                    progress.add(bytes);
                    Ok(())
                })
            }
        });
        counter
            .watch(
                task,
                |done, total| Stage::Copying { done, total },
                &mut on_stage,
            )
            .await
            .map_err(InstanceError::io(&origin))?;
        tracing::info!("instance files imported");
        Ok(())
    }

    async fn adopt(
        &self,
        loaders: &Loaders,
        candidate: &Candidate,
    ) -> Result<Instance, InstanceError> {
        let (Some(loader), Some(game_version)) = (candidate.loader, &candidate.game_version) else {
            let name = candidate.loader_name.as_ref().unwrap_or(&candidate.name);
            return Err(InstanceError::ImportUnsupported(name.clone()));
        };
        let loader_version = loaders
            .matching(loader, game_version, candidate.loader_version.clone())
            .await?;
        let instance = self
            .create(
                loaders,
                NewInstance {
                    name: candidate.name.clone(),
                    game_version: game_version.clone(),
                    loader,
                    loader_version,
                    icon: candidate.icon.clone(),
                },
            )
            .await?;
        for kind in SyncKind::iter() {
            self.set_instance_sync(instance.id, kind, false).await?;
        }
        if candidate.memory_max.is_none()
            && candidate.jvm_args.is_none()
            && candidate.resolution.is_none()
        {
            return Ok(instance);
        }
        self.update(
            loaders,
            instance.id,
            InstanceUpdate {
                name: instance.name.clone(),
                game_version: instance.game_version.clone(),
                loader: instance.loader,
                loader_version: instance.loader_version.clone(),
                java_runtime: None,
                memory_max: candidate.memory_max,
                jvm_args: candidate.jvm_args.clone(),
                resolution: candidate.resolution,
            },
        )
        .await
    }
}
