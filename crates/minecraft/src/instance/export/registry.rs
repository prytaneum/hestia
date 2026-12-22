use serde::Serialize;
use ts_rs::TS;

use super::exporter::Exporter;
use super::hestia::Hestia;
use super::mrpack::Mrpack;
use super::prism::Prism;
use crate::instance::InstanceError;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportFormat {
    pub id: String,
    pub name: String,
    pub extension: String,
    pub versioned: bool,
}

pub struct Exporters {
    registered: Vec<Box<dyn Exporter>>,
}

impl Default for Exporters {
    fn default() -> Self {
        Self {
            registered: vec![Box::new(Mrpack), Box::new(Prism), Box::new(Hestia)],
        }
    }
}

impl Exporters {
    pub(crate) fn formats(&self) -> Vec<ExportFormat> {
        self.registered
            .iter()
            .map(|exporter| ExportFormat {
                id: exporter.id().to_owned(),
                name: exporter.name().to_owned(),
                extension: exporter.extension().to_owned(),
                versioned: exporter.versioned(),
            })
            .collect()
    }

    pub(crate) fn get(&self, id: &str) -> Result<&dyn Exporter, InstanceError> {
        self.registered
            .iter()
            .find(|exporter| exporter.id() == id)
            .map(AsRef::as_ref)
            .ok_or_else(|| InstanceError::ExportFormatNotFound(id.to_owned()))
    }
}
