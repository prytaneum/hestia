//! Maps a channel name to a typed handler and routes a decoded request to it. An
//! unknown channel or a handler failure becomes a protocol-level error response,
//! so the caller always gets a well-formed `Response` back.

use std::any::TypeId;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use ipc::protocol::{Request, Response};
use proto::change::{ChangedEvent, Scope};
use proto::error::{EntryKind, EntryTarget, ErrorInfo};
use proto::Contract;
use serde_json::Value;
use tracing::Instrument;

use super::{CallContext, Caller, HandlerContext, Runtime};

/// A handler's typed failure is the canonical `ErrorInfo` — the same value the
/// socket carries and a front-end localizes.
pub type ServiceResult<T> = Result<T, ErrorInfo>;

/// Serialize an `ErrorInfo` into an error `Response`.
pub fn error_response(info: ErrorInfo) -> Response {
    Response::failure(serde_json::to_value(&info).unwrap_or(Value::Null))
}

/// Channels locked until a Minecraft account is signed in: you cannot use
/// Minecraft you don't own.
fn requires_account(channel: &str) -> bool {
    channel.starts_with("instance.") || channel.starts_with("sync.")
}

/// Refuse the caller unless a Minecraft account is signed in.
pub fn require_account(ctx: &HandlerContext) -> ServiceResult<()> {
    if ctx.runtime.engine().accounts().has_account() {
        return Ok(());
    }
    tracing::warn!("rejected: no signed-in account");
    Err(ErrorInfo::SignInRequired)
}

fn is_polled(channel: &str) -> bool {
    matches!(
        channel,
        "daemon.status" | "health.ping" | "process.list" | "process.status"
    )
}

type BoxFuture = Pin<Box<dyn Future<Output = Response> + Send>>;
type Handler = Arc<dyn Fn(Request, HandlerContext) -> BoxFuture + Send + Sync>;

struct Route {
    owners: &'static [&'static str],
    kind: Option<EntryKind>,
    handler: Handler,
}

#[derive(Default)]
pub struct Router {
    routes: HashMap<String, Route>,
}

impl Router {
    pub fn on(
        &mut self,
        channel: &str,
        owners: &'static [&'static str],
        kind: Option<EntryKind>,
        handler: Handler,
    ) {
        self.routes.insert(
            channel.to_string(),
            Route {
                owners,
                kind,
                handler,
            },
        );
    }

    /// The side of entry a channel is fixed to, when it is.
    pub fn kind_of(&self, channel: &str) -> Option<EntryKind> {
        self.routes.get(channel).and_then(|route| route.kind)
    }

    pub async fn route(&self, request: Request, call: CallContext) -> Response {
        let polled = is_polled(&request.channel);
        let span = tracing::info_span!(
            "req",
            channel = %request.channel,
            id = request.id.unwrap_or_default(),
            caller = %call.caller
        );
        async move {
            match self.routes.get(&request.channel) {
                Some(Route {
                    owners, handler, ..
                }) => {
                    let admission = match call.runtime.plugins().admit(owners) {
                        Ok(admission) => admission,
                        Err(refusal) => {
                            tracing::warn!(%refusal, "rejected: owner plugin is not enabled");
                            return error_response(refusal.into());
                        }
                    };
                    // A handler that ignores its context must still count as running.
                    let _held = admission.clone();
                    let ctx = HandlerContext::new(call, admission);
                    if request.channel.starts_with("plugin.")
                        && matches!(ctx.caller, Caller::Plugin(_))
                    {
                        tracing::warn!("rejected: a plugin calls a channel only a person may");
                        return error_response(ErrorInfo::PersonOnly {
                            channel: request.channel.clone(),
                        });
                    }
                    if requires_account(&request.channel) {
                        if let Err(refusal) = require_account(&ctx) {
                            return error_response(refusal);
                        }
                    }
                    let started = std::time::Instant::now();
                    let response = handler(request, ctx).await;
                    let elapsed_ms = started.elapsed().as_millis() as u64;
                    match (&response.error, polled) {
                        (Some(err), _) => {
                            tracing::warn!(error = %err, elapsed_ms, "request failed")
                        }
                        (None, true) => tracing::trace!(elapsed_ms, "request ok"),
                        (None, false) => tracing::debug!(elapsed_ms, "request ok"),
                    }
                    response
                }
                None => {
                    tracing::warn!("no handler for channel");
                    error_response(ErrorInfo::UnknownChannel {
                        channel: request.channel.clone(),
                    })
                }
            }
        }
        .instrument(span)
        .await
    }
}

fn publish_changed(runtime: &Runtime, scope: Scope, ids: Vec<String>) {
    runtime.hub().publish_topic(&ChangedEvent { scope, ids });
}

/// The registrar handed to every service: binds a typed contract handler onto the
/// router. The channel name and payload shapes come from the contract, so a
/// service physically cannot drift from the client SDK.
pub struct Channels<'r> {
    router: &'r mut Router,
}

impl<'r> Channels<'r> {
    pub fn new(router: &'r mut Router) -> Self {
        Channels { router }
    }

    /// Register a handler for contract `C`: decode `C::Params` (a malformed
    /// payload answers `bad_request`), invoke `f`, and encode the returned
    /// `C::Result`. The handler returns an `ErrorInfo` variant for a typed failure.
    pub fn handle<C, F, Fut>(&mut self, f: F)
    where
        C: Contract + 'static,
        C::Params: Send,
        F: Fn(C::Params, HandlerContext) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = ServiceResult<C::Result>> + Send + 'static,
    {
        self.bind::<C, F, Fut>(None, f);
    }

    /// [`Channels::handle`] for a channel that belongs to one kind of entry, named
    /// by its `server.` or `instance.` prefix. An absent `target.kind` takes that
    /// kind before the payload decodes and a different one is refused, so the
    /// channel the owner gate checked decides the side.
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

    /// One handler for the server and the instance twin of a shared verb.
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
        self.router.on(
            C::CHANNEL,
            C::OWNERS,
            kind,
            Arc::new(move |req: Request, ctx: HandlerContext| {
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
                                if scope == Scope::Entries {
                                    for id in changed.instances() {
                                        if runtime.engine().instances().get(&id).is_some() {
                                            runtime.plugins().instance_changed(&id);
                                        }
                                    }
                                }
                                publish_changed(&runtime, scope, changed.ids());
                            }
                            Response::success(payload)
                        }
                        Err(info) => error_response(info),
                    }
                })
            }),
        );
    }
}

/// Sets the kind of the entry a payload names: its `target`, or the payload
/// itself when the contract's params are the target. A kind already there must be
/// `kind`; it is never overwritten.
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

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use ipc::protocol::Request;
    use proto::change::ChangedEvent;
    use proto::profile::ServerProfile;
    use serde_json::{json, Value};
    use tokio::sync::mpsc::unbounded_channel;

    use super::requires_account;
    use crate::runtime::{CallContext, Caller, Changed, Runtime};

    fn changes(runtime: &Runtime) -> Arc<Mutex<Vec<ChangedEvent>>> {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        runtime.hub().listen(
            "test",
            Arc::new(move |topic: &str, payload: &Value| {
                if topic == "changed" {
                    sink.lock()
                        .unwrap()
                        .push(serde_json::from_value(payload.clone()).unwrap());
                }
            }),
        );
        seen
    }

    async fn call(runtime: &Arc<Runtime>, channel: &str, payload: Value) -> Value {
        let (out, _) = unbounded_channel();
        let ctx = CallContext {
            runtime: runtime.clone(),
            conn_id: 0,
            out,
            caller: Caller::Client,
            changed: Changed::default(),
            pinned: Default::default(),
        };
        let response = crate::services::make_router()
            .route(Request::new(channel, payload, None), ctx)
            .await;
        assert!(response.error.is_none(), "{:?}", response.error);
        response.payload
    }

    struct Ghost;
    impl proto::Contract for Ghost {
        const CHANNEL: &'static str = "ghost.ping";
        const OWNERS: &'static [&'static str] = &["ghost"];
        type Params = proto::Empty;
        type Result = proto::Empty;
    }

    #[tokio::test]
    async fn a_channel_whose_owner_is_not_enabled_answers_plugin_disabled_and_never_runs() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let ran = Arc::new(AtomicBool::new(false));
        let witness = ran.clone();
        let mut router = super::Router::default();
        super::Channels::new(&mut router).handle::<Ghost, _, _>(move |_, _| {
            let witness = witness.clone();
            async move {
                witness.store(true, Ordering::SeqCst);
                Ok(proto::Empty {})
            }
        });
        let (out, _) = unbounded_channel();
        let ctx = CallContext {
            runtime,
            conn_id: 0,
            out,
            caller: Caller::Client,
            changed: Changed::default(),
            pinned: Default::default(),
        };

        let response = router
            .route(Request::new("ghost.ping", json!({}), None), ctx)
            .await;

        let error = response.error.expect("refused");
        assert_eq!(error["kind"], "plugin_disabled");
        assert_eq!(error["plugin"], "ghost");
        assert!(!ran.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn a_handler_keeps_its_owners_enabled_until_it_returns() {
        use kernel::PluginError;

        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over_with(
            engine,
            home.path().join("d.log"),
            vec![Arc::new(crate::runtime::workload::tests::Owner("ghost"))],
        ));
        let (reached, mut reached_rx) = tokio::sync::mpsc::unbounded_channel();
        let release = Arc::new(tokio::sync::Notify::new());
        let gate = release.clone();
        let mut router = super::Router::default();
        super::Channels::new(&mut router).handle::<Ghost, _, _>(move |_, _| {
            let (reached, gate) = (reached.clone(), gate.clone());
            async move {
                let _ = reached.send(());
                gate.notified().await;
                Ok(proto::Empty {})
            }
        });
        let (out, _) = unbounded_channel();
        let call = CallContext {
            runtime: runtime.clone(),
            conn_id: 0,
            out,
            caller: Caller::Client,
            changed: Changed::default(),
            pinned: Default::default(),
        };
        let routed = tokio::spawn(async move {
            router
                .route(Request::new("ghost.ping", json!({}), None), call)
                .await
        });
        reached_rx.recv().await.unwrap();

        assert!(matches!(
            runtime.plugins().disable("ghost", false).await,
            Err(PluginError::Busy(id)) if id == "ghost"
        ));
        release.notify_one();
        assert!(routed.await.unwrap().error.is_none());
        runtime.plugins().disable("ghost", false).await.unwrap();
    }

    #[tokio::test]
    async fn a_raw_process_cannot_take_an_entrys_id() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let router = crate::services::make_router();
        for id in ["server-smp", "instance-abc_1", "SERVER-smp", "Instance-x"] {
            let (out, _) = unbounded_channel();
            let ctx = CallContext {
                runtime: runtime.clone(),
                conn_id: 0,
                out,
                caller: Caller::Client,
                changed: Changed::default(),
                pinned: Default::default(),
            };
            let request = Request::new("process.start", json!({ "id": id, "program": "x" }), None);
            let error = router.route(request, ctx).await.error.expect("refused");
            assert_eq!(error["kind"], "invalid_value", "{id}");
            assert_eq!(error["reason"], "process_id_reserved", "{id}");
        }
    }

    #[tokio::test]
    async fn a_plugin_cannot_call_the_registrys_channels() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let router = crate::services::make_router();
        let route = |caller: Caller| {
            let (out, _) = unbounded_channel();
            let ctx = CallContext {
                runtime: runtime.clone(),
                conn_id: 0,
                out,
                caller,
                changed: Changed::default(),
                pinned: Default::default(),
            };
            router.route(Request::new("plugin.list", json!({}), None), ctx)
        };

        let refused = route(Caller::Plugin(kernel::Chain::default().enter("p").unwrap())).await;
        let error = refused.error.expect("refused");
        assert_eq!(error["kind"], "person_only");
        assert_eq!(error["channel"], "plugin.list");
        assert!(route(Caller::Client).await.error.is_none());
    }

    #[tokio::test]
    async fn an_entry_call_names_the_stable_id_however_the_caller_spelled_it() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let record = engine
            .servers()
            .create(
                "My Server",
                Default::default(),
                ServerProfile::default(),
                None,
            )
            .unwrap();
        engine.servers().mark_ready(&record.id).unwrap();
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let seen = changes(&runtime);

        let renamed = call(
            &runtime,
            "server.rename",
            json!({ "target": { "kind": "server", "entry": "My Server" }, "name": "Other" }),
        )
        .await;

        let new_id = renamed["id"].as_str().unwrap();
        let events = seen.lock().unwrap();
        assert_eq!(events.len(), 1);
        let mut expected = vec![record.id.clone(), new_id.to_string()];
        expected.sort();
        expected.dedup();
        assert_eq!(events[0].ids, expected);
    }

    #[tokio::test]
    async fn a_call_that_resolves_nothing_changes_the_whole_scope() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let seen = changes(&runtime);

        call(
            &runtime,
            "config.set",
            json!({ "key": "instance.multi-session", "value": false }),
        )
        .await;

        let events = seen.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert!(events[0].ids.is_empty());
    }

    /// `entry.flavors|versions|loaders` read the catalogue and touch no entry, so
    /// they stay open without an account.
    #[test]
    fn only_instance_and_sync_channels_are_gated_on_an_account() {
        for channel in [
            "instance.launch",
            "instance.list",
            "instance.modpack.install",
            "instance.content.add",
            "instance.modpack.status",
            "instance.stop",
            "sync.set",
            "instance.sync.adopt",
        ] {
            assert!(requires_account(channel), "{channel} should be gated");
        }
        for channel in [
            "account.list",
            "server.start",
            "server.modpack.install",
            "server.content.add",
            "server.modpack.status",
            "content.search",
            "java.install",
            "entry.flavors",
            "entry.versions",
            "entry.loaders",
        ] {
            assert!(!requires_account(channel), "{channel} should be open");
        }
    }

    #[test]
    fn every_channel_is_owned_by_the_plugins_that_serve_it() {
        const CONTENT: &str = "content";
        const SERVERS: &str = "servers";
        const INSTANCES: &str = "instances";
        const OWNERSHIP: &[(&str, &[&str])] = &[
            ("server.content.", &[CONTENT, SERVERS]),
            ("server.modpack.", &[CONTENT, SERVERS]),
            ("server.", &[SERVERS]),
            ("instance.content.", &[CONTENT, INSTANCES]),
            ("instance.modpack.", &[CONTENT, INSTANCES]),
            ("instance.", &[INSTANCES]),
            ("sync.", &[INSTANCES]),
            ("screenshot.", &[INSTANCES]),
            ("content.", &[CONTENT]),
        ];
        const CORE_CATALOGUE: &[&str] = &["entry.flavors", "entry.versions", "entry.loaders"];

        let router = crate::services::make_router();
        for family in ["content.", "modpack."] {
            let verbs = |side: &str| {
                let prefix = format!("{side}.{family}");
                let mut verbs: Vec<_> = router
                    .routes
                    .keys()
                    .filter_map(|channel| channel.strip_prefix(&prefix).map(str::to_owned))
                    .collect();
                verbs.sort();
                verbs
            };
            assert!(!verbs("server").is_empty(), "no server.{family} verbs");
            assert_eq!(verbs("server"), verbs("instance"), "{family} twins");
        }
        for (channel, route) in &router.routes {
            let expected: &[&str] = OWNERSHIP
                .iter()
                .find(|(prefix, _)| channel.starts_with(prefix))
                .map_or(&[], |(_, owners)| *owners);
            assert_eq!(route.owners, expected, "owners of {channel}");
            assert!(
                !channel.starts_with("modpack.")
                    && (!channel.starts_with("entry.")
                        || CORE_CATALOGUE.contains(&channel.as_str())),
                "{channel} shares a verb across kinds, so no plugin's gate covers it"
            );
        }
    }

    #[tokio::test]
    async fn a_target_of_the_other_kind_is_refused_before_any_scope_check() {
        use kernel::HostCalls;
        use proto::error::{EntryKind, EntryTarget, ErrorInfo};

        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let router = Arc::new(crate::services::make_router());
        let calls = super::super::RouterCalls::new(router.clone(), &runtime);
        let chain = kernel::Chain::default().enter("p").unwrap();
        let instance = json!({ "kind": "instance", "entry": "x" });
        for (channel, payload) in [
            (
                "server.content.list",
                json!({ "target": instance, "kind": "mod" }),
            ),
            ("server.remove", instance.clone()),
        ] {
            let touched = [EntryTarget::new(EntryKind::Instance, "x")];
            let gated = calls
                .call(&chain, channel, payload.clone(), &touched)
                .await
                .unwrap_err();
            assert!(
                matches!(gated, ErrorInfo::MalformedRequest { .. }),
                "{channel} at the plugin gate: {gated:?}"
            );

            let (out, _) = unbounded_channel();
            let ctx = CallContext {
                runtime: runtime.clone(),
                conn_id: 0,
                out,
                caller: Caller::Client,
                changed: Changed::default(),
                pinned: Default::default(),
            };
            let routed = router
                .route(Request::new(channel, payload, None), ctx)
                .await;
            assert_eq!(
                routed.error.expect("refused")["kind"],
                "malformed_request",
                "{channel} at the router"
            );
        }
    }

    #[tokio::test]
    async fn a_channel_takes_its_own_kind_without_touching_the_content_kind() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let (out, _) = unbounded_channel();
        let ctx = CallContext {
            runtime,
            conn_id: 0,
            out,
            caller: Caller::Client,
            changed: Changed::default(),
            pinned: Default::default(),
        };

        let routed = crate::services::make_router()
            .route(
                Request::new(
                    "server.content.list",
                    json!({ "target": { "entry": "none" }, "kind": "mod" }),
                    None,
                ),
                ctx,
            )
            .await;

        let error = routed.error.expect("no such server");
        assert_eq!(error["kind"], "entry_not_found");
        assert_eq!(error["entry"], "server");
    }
}
