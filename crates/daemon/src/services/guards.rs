//! Preconditions shared by the domain registrars.
//!
//! An entry's tree has one lock ([`Claims`](crate::runtime::Claims)): a handler
//! that changes the entry takes its claim here and moves it into the job it
//! starts, so the check and the claim are a single step.

use engine::Side;
use proto::error::{EntryKind, EntryTarget, ErrorInfo, Field};
use proto::wire::{instance_process_id, server_process_id};

use crate::router::HandlerContext;
use crate::runtime::{create_key, Claim, Entry, JobKind};

/// What a handler that holds nothing is about to do to an entry.
pub(super) enum Intent {
    Read,
    /// Works inside it — a file edit, an instance launch — which any job that
    /// owns the tree would race. Allowed on a live entry: what the game holds
    /// open is its own to refuse.
    Idle,
}

/// What a handler that changes an entry takes: the claim, and whether the entry
/// must also be stopped (the JVM holds its jars open, locked on Windows). A
/// backup is the one claim that may be taken live: it flushes the world over
/// rcon first.
pub(super) struct Hold {
    kind: JobKind,
    stopped: bool,
}

impl Hold {
    pub(super) fn stopped(kind: JobKind) -> Self {
        Hold {
            kind,
            stopped: true,
        }
    }

    pub(super) fn live(kind: JobKind) -> Self {
        Hold {
            kind,
            stopped: false,
        }
    }
}

pub(super) fn side_for(kind: EntryKind) -> Side {
    match kind {
        EntryKind::Server => Side::Server,
        EntryKind::Instance => Side::Client,
    }
}

/// Resolve the entry a shared verb is aimed at, applying the guards of its kind.
pub(super) fn entry_for(
    ctx: &HandlerContext,
    target: &EntryTarget,
    intent: Intent,
) -> Result<Entry, ErrorInfo> {
    match target.kind {
        EntryKind::Server => Ok(server_for(ctx, &target.entry, intent)?.into()),
        EntryKind::Instance => Ok(instance_for(ctx, &target.entry, intent)?.into()),
    }
}

/// [`entry_for`], taking the entry's claim.
pub(super) fn entry_held(
    ctx: &HandlerContext,
    target: &EntryTarget,
    hold: Hold,
) -> Result<(Entry, Claim), ErrorInfo> {
    match target.kind {
        EntryKind::Server => {
            let (record, claim) = server_held(ctx, &target.entry, hold)?;
            Ok((record.into(), claim))
        }
        EntryKind::Instance => {
            let (record, claim) = instance_held(ctx, &target.entry, hold)?;
            Ok((record.into(), claim))
        }
    }
}

pub(super) fn server_for(
    ctx: &HandlerContext,
    reference: &str,
    intent: Intent,
) -> Result<engine::ServerRecord, ErrorInfo> {
    let record = find_server(ctx, reference)?;
    if let Intent::Idle = intent {
        refuse_provisioning(ctx, &record)?;
        refuse_held(
            ctx,
            EntryKind::Server,
            &server_process_id(&record.id),
            &record.name,
        )?;
    }
    Ok(record)
}

pub(super) fn server_held(
    ctx: &HandlerContext,
    reference: &str,
    hold: Hold,
) -> Result<(engine::ServerRecord, Claim), ErrorInfo> {
    let record = find_server(ctx, reference)?;
    refuse_provisioning(ctx, &record)?;
    let process_id = server_process_id(&record.id);
    let claim = take(ctx, EntryKind::Server, &process_id, &record.name, hold.kind)?;
    if hold.stopped && ctx.runtime.process_running(&process_id) {
        return Err(ErrorInfo::EntryRunning {
            entry: EntryKind::Server,
            name: record.name,
        });
    }
    Ok((record, claim))
}

pub(super) fn instance_for(
    ctx: &HandlerContext,
    reference: &str,
    intent: Intent,
) -> Result<engine::InstanceRecord, ErrorInfo> {
    let record = find_instance(ctx, reference)?;
    if let Intent::Idle = intent {
        refuse_held(
            ctx,
            EntryKind::Instance,
            &instance_process_id(&record.id),
            &record.name,
        )?;
    }
    Ok(record)
}

/// The id [`instance_for`] resolves, or blank where a blank reference names no
/// single instance.
pub(super) fn instance_id_if_named(
    ctx: &HandlerContext,
    reference: &str,
    intent: Intent,
) -> Result<String, ErrorInfo> {
    match reference.trim() {
        "" => Ok(String::new()),
        _ => Ok(instance_for(ctx, reference, intent)?.id),
    }
}

pub(super) fn instance_held(
    ctx: &HandlerContext,
    reference: &str,
    hold: Hold,
) -> Result<(engine::InstanceRecord, Claim), ErrorInfo> {
    let record = find_instance(ctx, reference)?;
    let claim = take(
        ctx,
        EntryKind::Instance,
        &instance_process_id(&record.id),
        &record.name,
        hold.kind,
    )?;
    if hold.stopped && ctx.runtime.instance_running(&record.id) {
        return Err(ErrorInfo::EntryRunning {
            entry: EntryKind::Instance,
            name: record.name,
        });
    }
    Ok((record, claim))
}

/// Resolve a server for a read and refuse unless it is up.
pub(super) fn server_running(
    ctx: &HandlerContext,
    reference: &str,
) -> Result<engine::ServerRecord, ErrorInfo> {
    let record = server_for(ctx, reference, Intent::Read)?;
    require_running(ctx, &record)?;
    Ok(record)
}

pub(super) fn require_running(
    ctx: &HandlerContext,
    record: &engine::ServerRecord,
) -> Result<(), ErrorInfo> {
    match ctx.runtime.process_running(&server_process_id(&record.id)) {
        true => Ok(()),
        false => Err(ErrorInfo::NotRunning {
            entry: EntryKind::Server,
            name: record.name.clone(),
        }),
    }
}

pub(super) fn require_field(value: &str, field: Field) -> Result<(), ErrorInfo> {
    match value.is_empty() {
        true => Err(ErrorInfo::FieldRequired { field }),
        false => Ok(()),
    }
}

fn take(
    ctx: &HandlerContext,
    side: EntryKind,
    key: &str,
    name: &str,
    kind: JobKind,
) -> Result<Claim, ErrorInfo> {
    ctx.runtime
        .claims()
        .claim(key.to_string(), kind)
        .map_err(|holder| busy(holder, side, name))
}

fn refuse_held(
    ctx: &HandlerContext,
    side: EntryKind,
    key: &str,
    name: &str,
) -> Result<(), ErrorInfo> {
    match ctx.runtime.claims().holder(key) {
        Some(holder) => Err(busy(holder, side, name)),
        None => Ok(()),
    }
}

fn refuse_provisioning(
    ctx: &HandlerContext,
    record: &engine::ServerRecord,
) -> Result<(), ErrorInfo> {
    match ctx.runtime.claims().holder(&create_key(&record.name)) {
        Some(_) => Err(ErrorInfo::Provisioning {
            name: record.name.clone(),
        }),
        None => Ok(()),
    }
}

fn busy(holder: JobKind, side: EntryKind, name: &str) -> ErrorInfo {
    let name = name.to_string();
    match holder {
        JobKind::Launch => ErrorInfo::EntryRunning { entry: side, name },
        JobKind::Install => ErrorInfo::Provisioning { name },
        JobKind::Update => ErrorInfo::UpdateInProgress { name },
        JobKind::Backup | JobKind::Restore => ErrorInfo::BackupInProgress { name },
        JobKind::Content | JobKind::Modpack => ErrorInfo::ContentInProgress { name },
        JobKind::Export => ErrorInfo::ExportInProgress { name },
    }
}

fn find_server(ctx: &HandlerContext, reference: &str) -> Result<engine::ServerRecord, ErrorInfo> {
    let record = ctx
        .runtime
        .engine()
        .servers()
        .get(reference)
        .ok_or_else(|| ErrorInfo::EntryNotFound {
            entry: EntryKind::Server,
            reference: reference.to_string(),
        })?;
    refuse_renamed(ctx, EntryKind::Server, reference, &record.id)?;
    ctx.changed.add(EntryKind::Server, &record.id);
    Ok(record)
}

fn find_instance(
    ctx: &HandlerContext,
    reference: &str,
) -> Result<engine::InstanceRecord, ErrorInfo> {
    let record = ctx
        .runtime
        .engine()
        .instances()
        .get(reference)
        .ok_or_else(|| ErrorInfo::EntryNotFound {
            entry: EntryKind::Instance,
            reference: reference.to_string(),
        })?;
    refuse_renamed(ctx, EntryKind::Instance, reference, &record.id)?;
    ctx.changed.add(EntryKind::Instance, &record.id);
    Ok(record)
}

/// The gate scope-checked the entry the reference named then; one that now names
/// another entry was renamed in between.
fn refuse_renamed(
    ctx: &HandlerContext,
    kind: EntryKind,
    reference: &str,
    id: &str,
) -> Result<(), ErrorInfo> {
    if ctx.pinned.holds(kind, reference, id) {
        return Ok(());
    }
    tracing::warn!(
        reference,
        "an entry was renamed between a plugin call's scope check and its handler"
    );
    Err(ErrorInfo::EntryNotFound {
        entry: kind,
        reference: reference.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use proto::error::{EntryKind, EntryTarget, ErrorInfo};
    use proto::game::ServerProfile;

    use super::find_server;
    use crate::router::{CallContext, Caller, HandlerContext, Pinned};
    use crate::runtime::Runtime;

    #[test]
    fn a_reference_renamed_after_the_scope_check_is_refused() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let mut ids = Vec::new();
        for name in ["Alpha", "Beta"] {
            let record = engine
                .servers()
                .create(name, Default::default(), ServerProfile::default(), None)
                .unwrap();
            engine.servers().mark_ready(&record.id).unwrap();
            ids.push(record.id);
        }
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let ctx = |pinned| {
            let call = CallContext {
                pinned,
                ..CallContext::detached(runtime.clone(), Caller::Client)
            };
            HandlerContext::new(call, runtime.plugins().admit(&[]).unwrap())
        };
        let pin = |id: &str| {
            Pinned::new(vec![(
                EntryTarget::new(EntryKind::Server, "Beta"),
                id.into(),
            )])
        };

        assert_eq!(find_server(&ctx(pin(&ids[1])), "Beta").unwrap().id, ids[1]);
        assert!(matches!(
            find_server(&ctx(pin(&ids[0])), "Beta"),
            Err(ErrorInfo::EntryNotFound { .. })
        ));
        assert!(
            matches!(
                find_server(&ctx(pin(&ids[1])), "Alpha"),
                Err(ErrorInfo::EntryNotFound { .. })
            ),
            "a reference the scope check never saw is refused"
        );
        let other_side = Pinned::new(vec![(
            EntryTarget::new(EntryKind::Instance, "Beta"),
            ids[1].clone(),
        )]);
        assert!(
            matches!(
                find_server(&ctx(other_side), "Beta"),
                Err(ErrorInfo::EntryNotFound { .. })
            ),
            "a pin of the other kind does not cover a server"
        );
    }
}
