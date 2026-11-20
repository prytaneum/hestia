use engine::Engine;
use proto::error::{EntryKind, EntryTarget, ErrorInfo};
use proto::plugin::EntryScope;

pub fn stable_id(engine: &Engine, target: &EntryTarget) -> Result<String, ErrorInfo> {
    let found = match target.kind {
        EntryKind::Server => engine.servers().get(&target.entry).map(|r| r.id),
        EntryKind::Instance => engine.instances().get(&target.entry).map(|r| r.id),
    };
    found.ok_or_else(|| ErrorInfo::EntryNotFound {
        entry: target.kind,
        reference: target.entry.clone(),
    })
}

/// A handler resolves the same names again, so one that now means another entry
/// (renamed in between) is refused rather than acted on.
#[derive(Clone, Debug, Default)]
pub struct Pinned(Vec<(EntryTarget, String)>);

impl Pinned {
    pub fn new(pins: Vec<(EntryTarget, String)>) -> Self {
        Pinned(pins)
    }

    /// A reference the gate never saw is refused, not waved through.
    pub fn holds(&self, kind: EntryKind, reference: &str, id: &str) -> bool {
        self.0.is_empty()
            || self.0.iter().any(|(target, pinned)| {
                target.kind == kind && target.entry == reference && pinned == id
            })
    }
}

pub fn resolve_scope(engine: &Engine, scope: EntryScope) -> Result<EntryScope, ErrorInfo> {
    let scope = scope.normalised();
    if scope.all {
        return Ok(scope);
    }
    if scope.ids.len() > EntryScope::MAX_IDS {
        return Err(ErrorInfo::MalformedRequest {
            detail: format!(
                "an entries scope lists at most {} entries",
                EntryScope::MAX_IDS
            ),
        });
    }
    let ids = scope
        .ids
        .iter()
        .map(|reference| {
            let server = engine.servers().get(reference).map(|r| r.id);
            let instance = engine.instances().get(reference).map(|r| r.id);
            match (server, instance) {
                (Some(id), None) | (None, Some(id)) => Ok(id),
                (Some(_), Some(_)) => Err(ErrorInfo::MalformedRequest {
                    detail: format!("'{reference}' names a server and an instance; use its id"),
                }),
                (None, None) => Err(ErrorInfo::MalformedRequest {
                    detail: format!("no server or instance '{reference}'"),
                }),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(EntryScope { all: false, ids }.normalised())
}
