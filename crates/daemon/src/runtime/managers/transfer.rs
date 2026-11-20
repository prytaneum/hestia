//! Instance import and export jobs.
//!
//! An export holds the claim of the instance it reads, so nothing rewrites the
//! tree while it is archived — an archive of neither state would result. An
//! import has no entry to claim yet (that is what it creates), exactly as a
//! modpack install that creates its entry has none.

use proto::error::EntryKind;
use proto::transfer::{ExportDone, ExportFormat, ImportDone, InstanceExport, InstanceImport};

use super::job::{Admitted, Spec};
use crate::runtime::{instance_info, Claim};

/// What a caller asks the manager to export; owns its strings since the job
/// outlives the request.
pub struct ExportOrder {
    /// Client-supplied job id; empty asks for an allocated one.
    pub id: String,
    pub instance_id: String,
    pub format: ExportFormat,
    pub destination: String,
    pub exclude: Vec<String>,
}

impl Admitted<'_> {
    pub fn start_export(&self, order: ExportOrder, claim: Claim) -> String {
        let ExportOrder {
            id,
            instance_id,
            format,
            destination,
            exclude,
        } = order;
        let spec = Spec {
            id,
            prefix: "instance-export",
            claim: Some(claim),
            subject: Spec::subject(EntryKind::Instance, &instance_id),
            admission: self.admission.clone(),
        };

        self.run::<InstanceExport, _>(spec, move |engine, reporter| {
            Box::pin(async move {
                let export = engine
                    .export_instance(
                        &instance_id,
                        &format,
                        &destination,
                        &exclude,
                        &reporter.job(),
                    )
                    .await?;
                Ok(ExportDone {
                    path: export.path.to_string_lossy().into_owned(),
                    size_bytes: export.size_bytes,
                    files: export.files,
                    warnings: export.warnings,
                })
            })
        })
    }

    pub fn start_import(&self, id: String, path: String, name: String) -> String {
        let spec = Spec {
            id,
            prefix: "instance-import",
            claim: None,
            subject: None,
            admission: self.admission.clone(),
        };

        let plugins = self.plugins.clone();
        self.run::<InstanceImport, _>(spec, move |engine, reporter| {
            Box::pin(async move {
                let import = engine
                    .import_instance(&path, &name, &reporter.job())
                    .await?;
                plugins.instance_changed(&import.record.id);
                // The view an import answers with is the same one
                // `instance.list` returns, so a front-end can drop it
                // straight into the library it already renders. A
                // just-imported instance has no sessions by definition.
                let instance = instance_info(engine, import.record, Vec::new());
                Ok(ImportDone {
                    format: import.format,
                    instance,
                    failures: import.failures,
                    warnings: import.warnings,
                })
            })
        })
    }
}
