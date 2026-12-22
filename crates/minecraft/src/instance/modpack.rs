use std::path::PathBuf;
use ts_rs::TS;

use db::Repository;
use db::minecraft::InstancePack;
use serde::Serialize;
use uuid::Uuid;

use super::{Instance, InstanceError, InstanceUpdate, Instances, NewInstance, Stage};
use crate::content::{
    Blocked, Content, ContentError, ContentKind, InstallRequest, PackArchive, PackManifest,
    Project, ProviderId, Target, Version,
};
use crate::loader::{LoaderKind, Loaders};

#[derive(Debug, Clone)]
pub enum PackOrigin {
    Remote(InstallRequest),
    Local(PathBuf),
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Modpack {
    pub name: String,
    pub version: String,
    pub provider: Option<ProviderId>,
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub icon_url: Option<String>,
    pub url: Option<String>,
    pub blocked: Vec<Blocked>,
    #[serde(skip)]
    pub files: Vec<String>,
}

impl Instances {
    #[tracing::instrument(skip_all)]
    pub async fn create_from_pack(
        &self,
        loaders: &Loaders,
        content: &Content,
        origin: &PackOrigin,
    ) -> Result<Instance, InstanceError> {
        let new = match origin {
            PackOrigin::Remote(request) => {
                let (project, version) = content.pack_version(request).await?;
                let game_version = version
                    .game_versions
                    .first()
                    .cloned()
                    .ok_or_else(|| ContentError::NotAPack(project.title.clone()))?;
                NewInstance {
                    name: project.title,
                    game_version,
                    loader: version
                        .loaders
                        .iter()
                        .find_map(|loader| loader.parse().ok())
                        .unwrap_or(LoaderKind::Vanilla),
                    loader_version: None,
                    icon: None,
                }
            }
            PackOrigin::Local(path) => {
                let manifest = content.read_pack(path).await?;
                NewInstance {
                    name: manifest.name,
                    game_version: manifest.game_version,
                    loader: manifest.loader,
                    loader_version: None,
                    icon: None,
                }
            }
        };
        self.create(loaders, new).await
    }

    #[tracing::instrument(skip(self, loaders, content, origin, on_stage))]
    pub async fn apply_pack(
        &self,
        id: Uuid,
        loaders: &Loaders,
        content: &Content,
        origin: &PackOrigin,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        on_stage(Stage::Resolving);
        let current = self.get(id).await?;
        let (archive, link) = match origin {
            PackOrigin::Remote(request) => {
                let (project, version) = content.pack_version(request).await?;
                let archive = content
                    .download_pack(&project, &version, |progress| {
                        on_stage(Stage::Downloading {
                            done: progress.done_bytes,
                            total: progress.total_bytes,
                        });
                    })
                    .await?;
                (archive, Some((project, version)))
            }
            PackOrigin::Local(path) => (PackArchive::local(path), None),
        };
        let previous = self
            .pack(id)
            .await?
            .map(|pack| pack.files)
            .unwrap_or_default();
        if let Some((project, version)) = &link {
            self.db
                .instance_packs()
                .upsert(&row(
                    id,
                    Some((project, version)),
                    &project.title,
                    &version.number,
                    &previous,
                    &[],
                )?)
                .await?;
        }
        let result = async {
            let manifest = content.read_pack(archive.path()).await?;
            self.retarget(loaders, &current, &manifest).await?;
            self.sync(id, None).await;
            self.sync_packs(id, content, None).await;
            self.db.instance_sync().forget(id, None).await?;
            let applied = content
                .apply_pack(
                    &self.paths.instance(id),
                    archive.path(),
                    &manifest,
                    &previous,
                    |progress| {
                        on_stage(Stage::Downloading {
                            done: progress.done_bytes,
                            total: progress.total_bytes,
                        });
                    },
                )
                .await?;
            self.sync(id, None).await;
            let link = link.as_ref().map(|(project, version)| (project, version));
            let (name, number) = match link {
                Some((project, version)) => (project.title.clone(), version.number.clone()),
                None => (manifest.name.clone(), manifest.version.clone()),
            };
            self.db
                .instance_packs()
                .upsert(&row(
                    id,
                    link,
                    &name,
                    &number,
                    &applied.files,
                    &applied.blocked,
                )?)
                .await?;
            tracing::info!("modpack applied");
            Ok(())
        }
        .await;
        archive.discard().await;
        result
    }

    #[tracing::instrument(skip(self, content, request, on_stage))]
    pub async fn link_pack(
        &self,
        id: Uuid,
        content: &Content,
        request: &InstallRequest,
        mut on_stage: impl FnMut(Stage),
    ) -> Result<(), InstanceError> {
        on_stage(Stage::Resolving);
        let (project, version) = content.pack_version(request).await?;
        let archive = content
            .download_pack(&project, &version, |progress| {
                on_stage(Stage::Downloading {
                    done: progress.done_bytes,
                    total: progress.total_bytes,
                });
            })
            .await?;
        let result = async {
            let manifest = content.read_pack(archive.path()).await?;
            let files = content
                .pack_files(&self.paths.instance(id), archive.path(), &manifest)
                .await?;
            self.db
                .instance_packs()
                .upsert(&row(
                    id,
                    Some((&project, &version)),
                    &project.title,
                    &version.number,
                    &files,
                    &[],
                )?)
                .await?;
            tracing::info!("modpack linked");
            Ok(())
        }
        .await;
        archive.discard().await;
        result
    }

    #[tracing::instrument(skip(self))]
    pub async fn unlink_pack(&self, id: Uuid) -> Result<(), InstanceError> {
        self.get(id).await?;
        self.db.instance_packs().delete(&id).await?;
        tracing::info!("modpack unlinked");
        Ok(())
    }

    pub async fn pack(&self, id: Uuid) -> Result<Option<Modpack>, InstanceError> {
        let Some(row) = self.db.instance_packs().get(&id).await? else {
            return Ok(None);
        };
        Ok(Some(Modpack {
            provider: row
                .provider
                .as_deref()
                .and_then(|provider| provider.parse().ok()),
            files: serde_json::from_str(&row.files).unwrap_or_default(),
            blocked: serde_json::from_str(&row.blocked).unwrap_or_default(),
            name: row.name,
            version: row.version,
            project_id: row.project_id,
            version_id: row.version_id,
            icon_url: row.icon_url,
            url: row.url,
        }))
    }

    pub async fn pack_update(
        &self,
        id: Uuid,
        content: &Content,
    ) -> Result<Option<Version>, InstanceError> {
        let Some(Modpack {
            provider: Some(provider),
            project_id: Some(project),
            version_id: Some(current),
            ..
        }) = self.pack(id).await?
        else {
            return Ok(None);
        };
        let versions = content
            .versions(
                &provider,
                &project,
                ContentKind::Modpack,
                &Target::default(),
            )
            .await?;
        Ok(crate::content::newest(versions).filter(|version| version.id != current))
    }

    async fn retarget(
        &self,
        loaders: &Loaders,
        current: &Instance,
        manifest: &PackManifest,
    ) -> Result<(), InstanceError> {
        let loader_version = loaders
            .matching(
                manifest.loader,
                &manifest.game_version,
                manifest.loader_version.clone(),
            )
            .await?;
        if current.game_version == manifest.game_version
            && current.loader == manifest.loader
            && current.loader_version == loader_version
        {
            return Ok(());
        }
        self.update(
            loaders,
            current.id,
            InstanceUpdate {
                name: current.name.clone(),
                game_version: manifest.game_version.clone(),
                loader: manifest.loader,
                loader_version,
                java_runtime: current.java_runtime.clone(),
                memory_max: current.memory_max,
                jvm_args: current.jvm_args.clone(),
                resolution: current.resolution,
            },
        )
        .await?;
        Ok(())
    }
}

fn row(
    id: Uuid,
    link: Option<(&Project, &Version)>,
    name: &str,
    version: &str,
    files: &[String],
    blocked: &[Blocked],
) -> Result<InstancePack, InstanceError> {
    Ok(InstancePack {
        instance_id: id,
        name: name.to_owned(),
        version: version.to_owned(),
        provider: link.map(|(project, _)| project.provider.to_string()),
        project_id: link.map(|(project, _)| project.id.clone()),
        version_id: link.map(|(_, version)| version.id.clone()),
        icon_url: link.and_then(|(project, _)| project.icon_url.clone()),
        url: link.map(|(project, _)| project.url.clone()),
        files: json(&files)?,
        blocked: json(&blocked)?,
    })
}

fn json(value: &impl Serialize) -> Result<String, InstanceError> {
    serde_json::to_string(value).map_err(|error| InstanceError::Internal(error.to_string()))
}
