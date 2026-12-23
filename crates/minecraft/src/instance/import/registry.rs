use std::path::PathBuf;
use ts_rs::TS;

use serde::Serialize;

use super::folder::Folder;
use super::importer::Importer;
use super::modrinth::ModrinthApp;
use super::prism::Prism;
use super::roots::{app_bundle, data_dir, flatpak};
use crate::instance::InstanceError;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ImportSource {
    pub id: String,
    pub name: Option<String>,
    pub root: Option<PathBuf>,
}

pub struct Importers {
    registered: Vec<Box<dyn Importer>>,
}

impl Default for Importers {
    fn default() -> Self {
        let data = data_dir();
        let under = |name: &str| data.as_ref().map(|dir| dir.join(name));
        Self {
            registered: vec![
                Box::new(Prism::new(
                    "prism",
                    "Prism Launcher",
                    "prismlauncher.cfg",
                    [
                        under("PrismLauncher"),
                        flatpak("org.prismlauncher.PrismLauncher", "PrismLauncher"),
                    ],
                )),
                Box::new(Prism::new(
                    "multimc",
                    "MultiMC",
                    "multimc.cfg",
                    [under("multimc"), under("MultiMC"), app_bundle("MultiMC")],
                )),
                Box::new(ModrinthApp::new([
                    under("ModrinthApp"),
                    under("com.modrinth.theseus"),
                ])),
                Box::new(Folder),
            ],
        }
    }
}

impl Importers {
    pub(crate) fn sources(&self) -> Vec<ImportSource> {
        self.registered
            .iter()
            .map(|importer| ImportSource {
                id: importer.id().to_owned(),
                name: importer.name().map(str::to_owned),
                root: importer.roots().into_iter().find(|root| root.is_dir()),
            })
            .collect()
    }

    pub(crate) fn get(&self, id: &str) -> Result<&dyn Importer, InstanceError> {
        self.registered
            .iter()
            .find(|importer| importer.id() == id)
            .map(AsRef::as_ref)
            .ok_or_else(|| InstanceError::ImportNotFound(id.to_owned()))
    }
}
