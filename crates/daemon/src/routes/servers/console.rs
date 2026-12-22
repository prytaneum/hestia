use std::time::Duration;

use api::servers::{
    Command, CommandSent, ConsoleEvent, ConsoleRequest, GetLogs, LogLine, LogSource, Logs,
    OpenConsole, SendCommand,
};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use common::error::ErrorPayload;
use minecraft::server as domain;
use tokio::sync::mpsc;
use tokio::time::{Instant, interval_at};

use super::server::status;
use crate::error::ApiError;
use crate::middleware::{Access, is_paired};
use crate::router::{Ctx, Routes};

const MAX_MESSAGE_BYTES: usize = 256 * 1024;
const HEARTBEAT: Duration = Duration::from_secs(30);

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, logs)
        .add(Access::Paired, send)
        .socket(Access::Paired, open);
}

async fn logs(ctx: Ctx, route: GetLogs, (): ()) -> Result<Logs, ApiError> {
    let query = domain::LogQuery {
        after: route.after,
        tail: route.tail,
        wait: false,
    };
    Ok(wire(ctx.state.servers().logs(&route.server, query).await?))
}

async fn send(
    ctx: Ctx,
    SendCommand { server }: SendCommand,
    Command { command }: Command,
) -> Result<CommandSent, ApiError> {
    let next = ctx.state.servers().command(&server, &command).await?;
    Ok(CommandSent { next })
}

async fn open(
    ctx: Ctx,
    route: OpenConsole,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let server = ctx.state.servers().get(&route.server).await?.id.to_string();
    let query = domain::LogQuery {
        after: route.after,
        tail: route.tail,
        wait: false,
    };
    Ok(upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(move |socket| async move {
            if let Err(error) = console(ctx, server, query, socket).await {
                tracing::debug!(%error, "console connection lost");
            }
        }))
}

async fn console(
    ctx: Ctx,
    server: String,
    mut query: domain::LogQuery,
    mut socket: WebSocket,
) -> Result<(), axum::Error> {
    let servers = ctx.state.servers();
    let mut heartbeat = interval_at(Instant::now() + HEARTBEAT, HEARTBEAT);
    let (replies, mut pending) = mpsc::unbounded_channel();
    let mut last = None;
    let paired = || is_paired(&ctx.state, &ctx.peer);
    while paired() {
        tokio::select! {
            logs = servers.logs(&server, query) => {
                if !paired() {
                    break;
                }
                let logs = match logs {
                    Ok(logs) => logs,
                    Err(error) => return emit(&mut socket, &rejected(&error)).await,
                };
                query = domain::LogQuery { after: Some(logs.next), tail: None, wait: true };
                let changed = last.as_ref() != Some(&logs.status);
                if changed || !logs.lines.is_empty() {
                    last = Some(logs.status.clone());
                    emit(&mut socket, &ConsoleEvent::Logs(wire(logs))).await?;
                }
            }
            message = socket.recv() => {
                let request = match message.transpose()? {
                    Some(Message::Text(text)) => serde_json::from_str(&text),
                    Some(Message::Close(_)) | None => return Ok(()),
                    Some(_) => continue,
                };
                if !paired() {
                    break;
                }
                match request {
                    Ok(ConsoleRequest::Command { command }) => {
                        let event = match servers.command(&server, &command).await {
                            Ok(next) => ConsoleEvent::Sent(CommandSent { next }),
                            Err(error) => rejected(&error),
                        };
                        emit(&mut socket, &event).await?;
                    }
                    Ok(ConsoleRequest::Complete { id, text }) => {
                        let (servers, server) = (servers.clone(), server.clone());
                        let replies = replies.clone();
                        tokio::spawn(async move {
                            let found = servers.complete(&server, text).await.unwrap_or_default();
                            let _ = replies.send(ConsoleEvent::Suggestions {
                                id,
                                start: found.start,
                                values: found.values,
                            });
                        });
                    }
                    Err(error) => tracing::debug!(%error, "ignoring an unknown console request"),
                }
            }
            Some(event) = pending.recv() => emit(&mut socket, &event).await?,
            _ = heartbeat.tick() => socket.send(Message::Ping(Default::default())).await?,
        }
    }
    Ok(())
}

async fn emit(socket: &mut WebSocket, event: &ConsoleEvent) -> Result<(), axum::Error> {
    let text = serde_json::to_string(event).map_err(axum::Error::new)?;
    socket.send(Message::Text(text.into())).await
}

fn rejected(error: &domain::ServerError) -> ConsoleEvent {
    ConsoleEvent::Rejected {
        error: ErrorPayload::of(error),
    }
}

fn wire(logs: domain::Logs) -> Logs {
    Logs {
        status: status(logs.status),
        lines: logs.lines.into_iter().map(line).collect(),
        next: logs.next,
    }
}

fn line(line: domain::LogLine) -> LogLine {
    LogLine {
        position: line.position,
        source: match line.source {
            domain::LogSource::Server => LogSource::Server,
            domain::LogSource::Command => LogSource::Command,
            domain::LogSource::Hestia => LogSource::Hestia,
        },
        text: line.text,
    }
}
