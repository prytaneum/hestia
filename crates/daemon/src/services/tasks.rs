//! A server's scheduled tasks. Storing one is all a handler does — the
//! scheduler loop in `runtime/scheduler.rs` is what runs them.

use proto::error::ErrorInfo;
use proto::server::{ServerTaskList, ServerTaskRemove, ServerTaskSave};
use proto::Empty;

use super::guards::{server_for, Intent};
use crate::runtime::{Caller, Channels};

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ServerTaskList, _, _>(|p, ctx| async move {
        let record = server_for(&ctx, &p.server, Intent::Read)?;
        Ok(record.tasks)
    });

    on.handle::<ServerTaskSave, _, _>(|p, ctx| async move {
        let record = server_for(&ctx, &p.server, Intent::Read)?;
        let mut task = p.task;
        task.saved_by = match &ctx.caller {
            Caller::Plugin(chain) => Some(chain.caller().unwrap_or_default().to_owned()),
            Caller::Client => record
                .tasks
                .iter()
                .find(|stored| stored.id == task.id)
                .and_then(|stored| stored.saved_by.clone()),
        };
        ctx.runtime
            .engine()
            .servers()
            .save_task(&record.id, task, common::now_unix())
            .map_err(crate::runtime::engine_error)
    });

    on.handle::<ServerTaskRemove, _, _>(|p, ctx| async move {
        let record = server_for(&ctx, &p.server, Intent::Read)?;
        match ctx
            .runtime
            .engine()
            .servers()
            .remove_task(&record.id, &p.id)
        {
            Ok(true) => Ok(Empty {}),
            Ok(false) => Err(ErrorInfo::TaskNotFound { id: p.id }),
            Err(e) => Err(crate::runtime::engine_error(e)),
        }
    });
}
