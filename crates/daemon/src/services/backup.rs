//! Server backups: create and restore are jobs, list and remove answer inline.

use proto::error::{ErrorInfo, Field};
use proto::server::{
    ServerBackupCreate, ServerBackupList, ServerBackupRemove, ServerBackupRestore,
};
use proto::wire::{server_process_id, JobStarted};
use proto::Empty;

use super::guards::{require_field, server_for, server_held, Hold, Intent};
use crate::jobs::BackupJob;
use crate::router::Channels;
use crate::runtime::JobKind;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ServerBackupCreate, _, _>(|p, ctx| async move {
        let (record, claim) = server_held(&ctx, &p.server, Hold::live(JobKind::Backup))?;
        if !record.ready() {
            return Err(ErrorInfo::Provisioning { name: record.name });
        }
        let live = ctx.runtime.process_running(&server_process_id(&record.id));
        let id = ctx.jobs().start_backup::<ServerBackupCreate>(
            BackupJob::ServerBackup {
                server_id: record.id,
                live,
                scheduled_retention: None,
            },
            p.id,
            claim,
        );
        Ok(JobStarted { id })
    });

    on.handle::<ServerBackupList, _, _>(|p, ctx| async move {
        let record = server_for(&ctx, &p.server, Intent::Read)?;
        ctx.runtime
            .engine()
            .server_backups(&record.id)
            .map_err(engine::error_info)
    });

    on.handle::<ServerBackupRestore, _, _>(|p, ctx| async move {
        require_field(&p.backup, Field::Backup)?;
        let (record, claim) = server_held(&ctx, &p.server, Hold::stopped(JobKind::Restore))?;
        let backups = ctx
            .runtime
            .engine()
            .server_backups(&record.id)
            .map_err(engine::error_info)?;
        if !backups.iter().any(|backup| backup.id == p.backup) {
            return Err(ErrorInfo::BackupNotFound {
                reference: p.backup.clone(),
            });
        }
        let id = ctx.jobs().start_backup::<ServerBackupRestore>(
            BackupJob::ServerRestore {
                server_id: record.id,
                backup: p.backup,
            },
            p.id,
            claim,
        );
        Ok(JobStarted { id })
    });

    on.handle::<ServerBackupRemove, _, _>(|p, ctx| async move {
        let record = server_for(&ctx, &p.server, Intent::Read)?;
        match ctx
            .runtime
            .engine()
            .remove_server_backup(&record.id, &p.backup)
        {
            Ok(true) => Ok(Empty {}),
            Ok(false) => Err(ErrorInfo::BackupNotFound {
                reference: p.backup.clone(),
            }),
            Err(e) => Err(engine::error_info(e)),
        }
    });
}
