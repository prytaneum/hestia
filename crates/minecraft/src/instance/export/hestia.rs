use async_trait::async_trait;

use super::archive::Archive;
use super::context::ExportContext;
use super::exporter::Exporter;
use super::manifest::{FILES, FORMAT, HestiaManifest, ICON, MANIFEST, ManifestIcon};
use crate::content::InstallRequest;
use crate::instance::{InstanceError, InstanceIcon};

pub(super) struct Hestia;

#[async_trait]
impl Exporter for Hestia {
    fn id(&self) -> &str {
        "hestia"
    }

    fn name(&self) -> &str {
        "Hestia"
    }

    fn extension(&self) -> &str {
        "hestia"
    }

    async fn plan(&self, context: &ExportContext<'_>) -> Result<Archive, InstanceError> {
        let instance = context.instance;
        let icon = match &instance.icon {
            Some(InstanceIcon::Generated { background, symbol }) => Some(ManifestIcon::Generated {
                background: background.clone(),
                symbol: symbol.clone(),
            }),
            Some(InstanceIcon::Image { .. }) if context.icon.is_some() => Some(ManifestIcon::Image),
            _ => None,
        };
        let pack = context.pack.and_then(|pack| {
            Some(InstallRequest {
                provider: pack.provider.clone()?,
                project_id: pack.project_id.clone()?,
                version_id: Some(pack.version_id.clone()?),
            })
        });
        let manifest = HestiaManifest {
            format: FORMAT,
            name: instance.name.clone(),
            game_version: instance.game_version.clone(),
            loader: instance.loader,
            loader_version: instance.loader_version.clone(),
            memory_max: instance.memory_max,
            jvm_args: instance.jvm_args.clone(),
            resolution: instance.resolution,
            icon,
            pack,
        };
        let mut archive = Archive::default();
        archive.entry(
            MANIFEST,
            serde_json::to_vec_pretty(&manifest)
                .map_err(|error| InstanceError::Internal(error.to_string()))?,
        );
        if let Some(icon) = context.icon {
            archive.entry(ICON, icon.to_vec());
        }
        for (path, size) in context.files {
            archive.file(context.root, path, *size, FILES);
        }
        Ok(archive)
    }
}
