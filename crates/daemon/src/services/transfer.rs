//! Instance import and export.
//!
//! Export is guarded exactly as a backup is — stopped, and racing no content,
//! pack or transfer job — because it reads the same tree those write. Import
//! guards nothing: it creates the entry it fills, so there is no entry yet for
//! anything to race.

use proto::error::{ErrorInfo, Field};
use proto::instance::{
    InstanceExport, InstanceExportContents, InstanceExportFormats, InstanceImport,
    InstanceImportInspect,
};
use proto::wire::JobStarted;

use super::guards::{instance_for, instance_held, Hold, Intent};
use crate::jobs::ExportOrder;
use crate::router::Channels;
use crate::runtime::JobKind;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<InstanceExport, _, _>(|p, ctx| async move {
        let (record, claim) = instance_held(&ctx, &p.instance, Hold::stopped(JobKind::Export))?;
        let order = ExportOrder {
            id: p.id,
            instance_id: record.id,
            format: p.format,
            destination: p.destination,
            exclude: p.exclude,
        };
        let id = ctx.jobs().start_export(order, claim);
        Ok(JobStarted { id })
    });

    on.handle::<InstanceExportFormats, _, _>(|_, ctx| async move {
        Ok(ctx.runtime.engine().export_formats())
    });

    on.handle::<InstanceExportContents, _, _>(|p, ctx| async move {
        let record = instance_for(&ctx, &p.instance, Intent::Read)?;
        let entries = ctx
            .runtime
            .engine()
            .export_contents(&record.id)
            .map_err(engine::error_info)?;
        Ok(entries)
    });

    on.handle::<InstanceImport, _, _>(|p, ctx| async move {
        require_path(&p.path)?;
        let id = ctx.jobs().start_import(p.id, p.path, p.name);
        Ok(JobStarted { id })
    });

    on.handle::<InstanceImportInspect, _, _>(|p, ctx| async move {
        require_path(&p.path)?;
        ctx.runtime
            .engine()
            .inspect_archive(&p.path)
            .await
            .map_err(engine::error_info)
    });
}

fn require_path(path: &str) -> Result<(), ErrorInfo> {
    match path.trim().is_empty() {
        true => Err(ErrorInfo::FieldRequired { field: Field::Path }),
        false => Ok(()),
    }
}
