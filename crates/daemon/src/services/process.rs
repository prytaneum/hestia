//! The raw supervisor surface: start, stop, and inspect any supervised process.

use engine::StartError;
use proto::entry::{
    ProcessList, ProcessLogs, ProcessSpec, ProcessStart, ProcessStartResult, ProcessStatus,
    ProcessStop,
};
use proto::error::ErrorInfo;
use proto::Empty;

use crate::router::Channels;

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ProcessStart, _, _>(|spec, ctx| async move {
        let spec = ProcessSpec {
            owner: None,
            ..spec
        };
        match ctx.runtime.processes().start(spec).await {
            Ok(info) => Ok(ProcessStartResult {
                id: info.id,
                pid: info.pid,
            }),
            Err(StartError::EmptyProgram) => Err(ErrorInfo::FieldRequired {
                field: proto::error::Field::Program,
            }),
            Err(StartError::InvalidId(_)) => Err(ErrorInfo::InvalidValue {
                field: proto::error::Field::ProcessId,
                reason: proto::error::Reason::ProcessIdCharset,
            }),
            Err(StartError::ReservedId(_)) => Err(ErrorInfo::InvalidValue {
                field: proto::error::Field::ProcessId,
                reason: proto::error::Reason::ProcessIdReserved,
            }),
            Err(e @ (StartError::Spawn { .. } | StartError::HeldWithStdin)) => {
                Err(ErrorInfo::Internal {
                    detail: format!("cannot spawn process: {e}"),
                })
            }
        }
    });

    on.handle::<ProcessStop, _, _>(|p, ctx| async move {
        if ctx.runtime.processes().stop(&p.id) {
            Ok(Empty {})
        } else {
            Err(ErrorInfo::ProcessNotFound { id: p.id.clone() })
        }
    });

    on.handle::<ProcessList, _, _>(
        |_: Empty, ctx| async move { Ok(ctx.runtime.processes().list()) },
    );

    on.handle::<ProcessStatus, _, _>(|p, ctx| async move {
        ctx.runtime
            .processes()
            .status(&p.id)
            .ok_or_else(|| ErrorInfo::ProcessNotFound { id: p.id.clone() })
    });

    on.handle::<ProcessLogs, _, _>(|p, ctx| async move {
        match ctx.runtime.processes().logs(&p.id, p.tail) {
            Some(lines) => Ok(lines),
            None => Err(ErrorInfo::ProcessNotFound { id: p.id.clone() }),
        }
    });
}
