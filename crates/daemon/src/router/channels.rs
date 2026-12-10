use std::any::TypeId;
use std::future::Future;
use std::sync::Arc;

use client::transport::protocol::{Request, Response};
use proto::error::{EntryKind, EntryTarget, ErrorInfo};
use proto::wire::{ChangedEvent, Scope};
use proto::Contract;
use serde_json::Value;

use super::{error_response, Changed, Handler, HandlerContext, Route, Router, ServiceResult};
use crate::runtime::{entry_changed, stable_id, Runtime};

/// The registrar handed to every service: binds a typed contract handler onto the
/// router. The channel name and payload shapes come from the contract, so a
/// service cannot drift from the client SDK.
pub struct Channels<'r> {
    router: &'r mut Router,
}

impl<'r> Channels<'r> {
    pub fn new(router: &'r mut Router) -> Self {
        Channels { router }
    }

    /// Register a handler for contract `C`: decode `C::Params` (a malformed
    /// payload answers `bad_request`), invoke `f`, and encode `C::Result`.
    pub fn handle<C, F, Fut>(&mut self, f: F)
    where
        C: Contract + 'static,
        C::Params: Send,
        F: Fn(C::Params, HandlerContext) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = ServiceResult<C::Result>> + Send + 'static,
    {
        self.bind::<C, F, Fut>(None, f);
    }

    /// An absent `target.kind` takes the channel's kind before the payload
    /// decodes and a different one is refused, so the channel the owner gate
    /// checked decides the side.
    pub fn handle_for<C, F, Fut>(&mut self, f: F)
    where
        C: Contract + 'static,
        C::Params: Send,
        F: Fn(C::Params, HandlerContext) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = ServiceResult<C::Result>> + Send + 'static,
    {
        let kind = match C::CHANNEL.split_once('.') {
            Some(("server", _)) => EntryKind::Server,
            Some(("instance", _)) => EntryKind::Instance,
            _ => panic!("{} is not a server or instance channel", C::CHANNEL),
        };
        self.bind::<C, F, Fut>(Some(kind), f);
    }

    /// [`handle_for`](Self::handle_for) over both kinds' channels.
    pub fn twins<S, I, F, Fut>(&mut self, f: F)
    where
        S: Contract + 'static,
        I: Contract<Params = S::Params, Result = S::Result> + 'static,
        S::Params: Send,
        F: Fn(S::Params, HandlerContext) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = ServiceResult<S::Result>> + Send + 'static,
    {
        self.handle_for::<S, F, Fut>(f.clone());
        self.handle_for::<I, F, Fut>(f);
    }

    fn bind<C, F, Fut>(&mut self, kind: Option<EntryKind>, f: F)
    where
        C: Contract + 'static,
        C::Params: Send,
        F: Fn(C::Params, HandlerContext) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = ServiceResult<C::Result>> + Send + 'static,
    {
        let handler: Handler = Arc::new(move |req: Request, ctx: HandlerContext| {
            let f = f.clone();
            Box::pin(async move {
                let mut payload = req.payload;
                if let Some(kind) = kind {
                    if let Err(refusal) = aim::<C>(&mut payload, kind) {
                        return error_response(refusal);
                    }
                }
                let params: C::Params = match serde_json::from_value(payload) {
                    Ok(p) => p,
                    Err(e) => {
                        return error_response(ErrorInfo::MalformedRequest {
                            detail: e.to_string(),
                        })
                    }
                };
                let runtime = ctx.runtime.clone();
                let changed = ctx.changed.clone();
                match f(params, ctx).await {
                    Ok(result) => {
                        let payload = serde_json::to_value(result).unwrap_or(Value::Null);
                        if let Some(scope) = C::CHANGES {
                            publish_changed(&runtime, scope, &changed);
                        }
                        Response::success(payload)
                    }
                    Err(info) => error_response(info),
                }
            })
        });
        self.router.routes.insert(
            C::CHANNEL.to_string(),
            Route {
                owners: C::OWNERS,
                kind,
                handler,
            },
        );
    }
}

fn publish_changed(runtime: &Runtime, scope: Scope, changed: &Changed) {
    if scope == Scope::Entries {
        for (kind, id) in changed.entries() {
            if stable_id(runtime.engine(), &EntryTarget::new(kind, &id)).is_ok() {
                entry_changed(runtime.plugins(), kind, &id);
            }
        }
    }
    runtime.hub().publish_topic(&ChangedEvent {
        scope,
        ids: changed.ids(),
    });
}

/// A kind already there must be `kind`; it is never overwritten.
fn aim<C: Contract + 'static>(payload: &mut Value, kind: EntryKind) -> ServiceResult<()> {
    let direct = TypeId::of::<C::Params>() == TypeId::of::<EntryTarget>();
    let wanted = serde_json::to_value(kind).unwrap_or(Value::Null);
    let target = if direct {
        Some(payload)
    } else {
        match payload {
            Value::Object(fields) => Some(
                fields
                    .entry("target")
                    .and_modify(|target| {
                        if target.is_null() {
                            *target = Value::Object(Default::default());
                        }
                    })
                    .or_insert_with(|| Value::Object(Default::default())),
            ),
            _ => None,
        }
    };
    if let Some(Value::Object(target)) = target {
        match target.get("kind") {
            Some(given) if *given != wanted => {
                return Err(ErrorInfo::MalformedRequest {
                    detail: format!("{} takes a {kind} target", C::CHANNEL),
                });
            }
            Some(_) => {}
            None => {
                target.insert("kind".to_string(), wanted);
            }
        }
    }
    Ok(())
}
