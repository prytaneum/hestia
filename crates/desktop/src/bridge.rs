//! The daemon bridge: one shared client connection, a generic `ipc_call` for the frontend's
//! typed calls, and daemon events forwarded into the webview. There is deliberately no Tauri
//! command per channel: the daemon validates every payload against the wire contract.

use std::sync::Arc;
use std::time::{Duration, Instant};

use client::proto::contract::DEFAULT_TIMEOUT;
use client::{Client, IpcError};
use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;

use crate::commands::splash;

/// The webview event carrying every daemon push: `{ topic, payload }`.
const EVENT_CHANNEL: &str = "hestia:event";
const CONNECTION_CHANNEL: &str = "hestia:connection";

const WATCH_INTERVAL: Duration = Duration::from_secs(2);
const STOP_WAIT: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Bridge {
    state: Mutex<Connection>,
}

#[derive(Default)]
struct Connection {
    client: Option<Arc<Client>>,
    failed_at: Option<Instant>,
    announced: Option<ConnectionState>,
}

impl Connection {
    /// A down daemon costs one socket attempt per `WATCH_INTERVAL`, not one
    /// per call: the webview keeps issuing reads while it is offline.
    fn backing_off(&self) -> bool {
        self.failed_at
            .is_some_and(|at| at.elapsed() < WATCH_INTERVAL)
    }
}

#[derive(Serialize, Clone)]
struct EventPayload {
    topic: String,
    payload: Value,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum ConnectionState {
    Connected,
    Disconnected,
}

/// The uniform rejection shape of `ipc_call`: daemon error codes pass through
/// (`not_found`, `bad_request`, …); transport failures get stable codes of
/// their own (`timeout`, `connection_lost`, `transport`).
#[derive(Serialize, Debug)]
pub struct CallError {
    code: String,
    message: String,
    /// The serialized `proto::error::ErrorInfo` the webview localizes from;
    /// `null` for transport failures with no daemon error.
    info: Value,
}

impl CallError {
    /// A shell-side failure with no daemon error code of its own.
    pub(crate) fn other(message: impl Into<String>) -> Self {
        CallError {
            code: "error".into(),
            message: message.into(),
            info: Value::Null,
        }
    }

    pub(crate) fn daemon_answered(&self) -> bool {
        !self.info.is_null()
    }

    pub(crate) fn busy(&self) -> bool {
        self.info.get("kind").and_then(Value::as_str) == Some("plugin_busy")
    }

    fn offline() -> Self {
        CallError {
            code: "connection_lost".into(),
            message: "the daemon is not running".into(),
            info: Value::Null,
        }
    }
}

impl From<IpcError> for CallError {
    fn from(error: IpcError) -> Self {
        let (code, info) = match &error {
            IpcError::Daemon { code, info, .. } => (code.clone(), info.clone()),
            IpcError::Timeout(_) => ("timeout".into(), Value::Null),
            IpcError::ConnectionLost => ("connection_lost".into(), Value::Null),
            IpcError::IncompatibleVersion { .. } => ("version_mismatch".into(), Value::Null),
            _ => ("transport".into(), Value::Null),
        };
        CallError {
            code,
            message: error.to_string(),
            info,
        }
    }
}

impl From<std::io::Error> for CallError {
    fn from(error: std::io::Error) -> Self {
        CallError::other(error.to_string())
    }
}

impl From<serde_json::Error> for CallError {
    fn from(error: serde_json::Error) -> Self {
        CallError::other(error.to_string())
    }
}

#[tauri::command]
pub async fn ipc_call(
    app: AppHandle,
    channel: String,
    payload: Value,
    timeout_ms: Option<u64>,
) -> Result<Value, CallError> {
    let client = acquire(&app).await?;
    let timeout = timeout_ms.map_or(DEFAULT_TIMEOUT, Duration::from_millis);
    let response = match client.session().call_raw(&channel, payload, timeout).await {
        Ok(response) => response,
        Err(error) => {
            tracing::warn!(channel, %error, "call failed");
            if client.session().is_closed() {
                release(&app, &client).await;
            }
            return Err(error.into());
        }
    };
    Ok(client::must(response)?.payload)
}

/// Notices a lost daemon and reconnects to one that comes back, never spawning: a
/// deliberately stopped daemon must stay stopped.
pub fn watch(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(WATCH_INTERVAL).await;
            let bridge = app.state::<Bridge>();
            let mut state = bridge.state.lock().await;
            match state.client.as_ref() {
                Some(client) if client.session().is_closed() => {
                    tracing::info!("daemon connection lost");
                    disconnect(&app, &mut state);
                }
                Some(_) => {}
                None => {
                    let _ = adopt(&app, &mut state, connect(&app).await);
                }
            }
        }
    });
}

/// Opening the desktop is a deliberate launch, so this spawns `hestiad` when none is
/// running. `ipc_call` still never spawns.
pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let bridge = app.state::<Bridge>();
        let mut state = bridge.state.lock().await;
        let outcome = match connect(&app).await {
            Ok(client) => adopt(&app, &mut state, Ok(client)).map(|_| ()),
            Err(_) => {
                splash::daemon(&app, splash::Daemon::Starting);
                ensure_started(&app, &mut state).await
            }
        };
        if let Err(error) = outcome {
            tracing::warn!(?error, "could not start the daemon at shell start");
        }
        splash::daemon(&app, splash::Daemon::Done);
    });
}

pub(crate) async fn acquire(app: &AppHandle) -> Result<Arc<Client>, CallError> {
    let bridge = app.state::<Bridge>();
    let mut state = bridge.state.lock().await;
    if let Some(client) = state.client.as_ref() {
        if !client.session().is_closed() {
            return Ok(client.clone());
        }
        disconnect(app, &mut state);
    }
    if state.backing_off() {
        return Err(CallError::offline());
    }
    let connected = connect(app).await;
    adopt(app, &mut state, connected)
}

#[tauri::command]
pub async fn start_daemon(app: AppHandle, bridge: State<'_, Bridge>) -> Result<(), CallError> {
    let mut state = bridge.state.lock().await;
    ensure_started(&app, &mut state).await
}

/// Start the daemon again once the one that was asked to stop has gone;
/// `start_daemon` alone would reach it on its way out.
#[tauri::command]
pub async fn relaunch_daemon(app: AppHandle, bridge: State<'_, Bridge>) -> Result<(), CallError> {
    let stopping = bridge.state.lock().await.client.clone();
    if let Some(client) = stopping {
        tokio::time::timeout(STOP_WAIT, client.session().closed())
            .await
            .map_err(|_| CallError::other("the daemon did not stop"))?;
    }
    let mut state = bridge.state.lock().await;
    ensure_started(&app, &mut state).await
}

async fn ensure_started(app: &AppHandle, state: &mut Connection) -> Result<(), CallError> {
    if state
        .client
        .as_ref()
        .is_some_and(|c| !c.session().is_closed())
    {
        return Ok(());
    }
    tracing::info!("starting the daemon");
    let started = match Client::start().await {
        Ok(client) => attach(app, client).await,
        Err(error) => Err(error.into()),
    };
    adopt(app, state, started).map(|_| ())
}

fn adopt(
    app: &AppHandle,
    state: &mut Connection,
    connected: Result<Arc<Client>, CallError>,
) -> Result<Arc<Client>, CallError> {
    match connected {
        Ok(client) => {
            state.client = Some(client.clone());
            state.failed_at = None;
            announce(app, state, ConnectionState::Connected);
            Ok(client)
        }
        Err(error) => {
            state.failed_at = Some(Instant::now());
            announce(app, state, ConnectionState::Disconnected);
            Err(error)
        }
    }
}

fn disconnect(app: &AppHandle, state: &mut Connection) {
    state.client = None;
    announce(app, state, ConnectionState::Disconnected);
}

/// Only transitions reach the webview; a repeat is noise it would react to.
fn announce(app: &AppHandle, state: &mut Connection, next: ConnectionState) {
    if state.announced == Some(next) {
        return;
    }
    state.announced = Some(next);
    let _ = app.emit(CONNECTION_CHANNEL, next);
}

async fn release(app: &AppHandle, lost: &Arc<Client>) {
    let bridge = app.state::<Bridge>();
    let mut state = bridge.state.lock().await;
    if state
        .client
        .as_ref()
        .is_some_and(|held| Arc::ptr_eq(held, lost))
    {
        tracing::info!("daemon connection released");
        disconnect(app, &mut state);
    }
}

async fn connect(app: &AppHandle) -> Result<Arc<Client>, CallError> {
    attach(app, Client::connect().await?).await
}

async fn attach(app: &AppHandle, client: Client) -> Result<Arc<Client>, CallError> {
    let client = Arc::new(client);
    let emitter = app.clone();
    let mut events = client.session().listen_drawing_plugins().await?;
    tauri::async_runtime::spawn(async move {
        while let Some(event) = events.recv().await {
            let _ = emitter.emit(
                EVENT_CHANNEL,
                EventPayload {
                    topic: event.topic,
                    payload: event.payload,
                },
            );
        }
    });
    tracing::info!("connected to the daemon");
    Ok(client)
}
