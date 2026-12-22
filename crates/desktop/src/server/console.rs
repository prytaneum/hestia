use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use api::servers::{ConsoleEvent, ConsoleRequest, OpenConsole};
use client::{Client, ClientError};
use common::error::ErrorPayload;
use serde::Serialize;
use tauri::State;
use tauri::ipc::Channel;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tracing::Instrument;

use super::streams::Streams;
use crate::command::CommandResult;
use crate::daemon::Remotes;

const HISTORY_LINES: u32 = 2000;
const RECONNECT_DELAY: Duration = Duration::from_secs(2);

#[derive(Clone, Serialize)]
#[serde(untagged)]
pub enum ConsoleUpdate {
    Link(ConsoleLink),
    Event(ConsoleEvent),
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ConsoleLink {
    Connected,
    Disconnected { error: ErrorPayload },
}

#[tauri::command]
#[tracing::instrument(
    level = "debug",
    skip(remotes, streams, on_update),
    err(level = "warn", Debug)
)]
pub async fn open_console(
    remotes: State<'_, Remotes>,
    streams: State<'_, Streams>,
    remote: String,
    server: String,
    on_update: Channel<ConsoleUpdate>,
) -> CommandResult<u32> {
    let client = remotes.client(&remote)?;
    let (sender, requests) = unbounded_channel();
    let route = OpenConsole {
        server,
        after: None,
        tail: Some(HISTORY_LINES),
    };
    let span = tracing::Span::current();
    let task =
        tauri::async_runtime::spawn(follow(client, route, requests, on_update).instrument(span));
    Ok(streams.add(task, Some(sender)))
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(streams, request))]
pub async fn send_console(
    streams: State<'_, Streams>,
    id: u32,
    request: ConsoleRequest,
) -> CommandResult<()> {
    streams.request(id, request);
    Ok(())
}

async fn follow(
    client: Arc<Client>,
    mut route: OpenConsole,
    mut requests: UnboundedReceiver<ConsoleRequest>,
    on_update: Channel<ConsoleUpdate>,
) {
    loop {
        let Err(error) = attend(&client, &mut route, &mut requests, &on_update).await;
        tracing::debug!(%error, "console connection lost");
        let _ = on_update.send(ConsoleUpdate::Link(ConsoleLink::Disconnected {
            error: ErrorPayload::of(&error),
        }));
        if matches!(
            error,
            ClientError::Daemon { .. } | ClientError::NotPaired(_)
        ) {
            return;
        }
        tokio::time::sleep(RECONNECT_DELAY).await;
        while requests.try_recv().is_ok() {}
    }
}

async fn attend(
    client: &Client,
    route: &mut OpenConsole,
    requests: &mut UnboundedReceiver<ConsoleRequest>,
    on_update: &Channel<ConsoleUpdate>,
) -> Result<Infallible, ClientError> {
    let mut connection = client.open(route).await?;
    let _ = on_update.send(ConsoleUpdate::Link(ConsoleLink::Connected));
    loop {
        tokio::select! {
            event = connection.next() => {
                let event = event?;
                if let ConsoleEvent::Logs(logs) = &event {
                    route.after = Some(logs.next);
                }
                let _ = on_update.send(ConsoleUpdate::Event(event));
            }
            Some(request) = requests.recv() => connection.send(&request).await?,
        }
    }
}
