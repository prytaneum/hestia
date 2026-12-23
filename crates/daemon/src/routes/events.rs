use api::events::{
    Event, InstallPlannedEvent, InstallProgressEvent, PlannedContent, ServerChangedEvent,
    StatusEvent, WatchEvents,
};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use minecraft::server::{ServerEvent, ServerManager};
use tokio::sync::broadcast::error::RecvError;

use super::servers::server::status;
use crate::error::ApiError;
use crate::middleware::{Access, is_paired};
use crate::router::{Ctx, Routes};
use crate::socket::{emit, heartbeat};

pub fn register(routes: &mut Routes) {
    routes.socket(Access::Paired, open);
}

async fn open(ctx: Ctx, _: WatchEvents, upgrade: WebSocketUpgrade) -> Result<Response, ApiError> {
    Ok(upgrade.on_upgrade(move |socket| async move {
        if let Err(error) = watch(ctx, socket).await {
            tracing::debug!(%error, "event connection lost");
        }
    }))
}

async fn watch(ctx: Ctx, mut socket: WebSocket) -> Result<(), axum::Error> {
    let servers = ctx.state.servers();
    let paired = || is_paired(&ctx.state, &ctx.peer);
    let mut heartbeat = heartbeat();
    let mut events = servers.subscribe();
    snapshot(servers, &mut socket).await?;
    while paired() {
        tokio::select! {
            event = events.recv() => {
                if !paired() {
                    break;
                }
                match event {
                    Ok(event) => emit(&mut socket, &wire(event)).await?,
                    Err(RecvError::Lagged(_)) => snapshot(servers, &mut socket).await?,
                    Err(RecvError::Closed) => break,
                }
            }
            message = socket.recv() => match message.transpose()? {
                Some(Message::Close(_)) | None => break,
                Some(_) => {}
            },
            _ = heartbeat.tick() => socket.send(Message::Ping(Default::default())).await?,
        }
    }
    Ok(())
}

async fn snapshot(servers: &ServerManager, socket: &mut WebSocket) -> Result<(), axum::Error> {
    let statuses = servers.statuses().await.map_err(axum::Error::new)?;
    for (id, status) in statuses {
        emit(socket, &wire(ServerEvent::Status { id, status })).await?;
    }
    Ok(())
}

fn wire(event: ServerEvent) -> Event {
    match event {
        ServerEvent::Status {
            id,
            status: current,
        } => Event::Status(StatusEvent {
            id,
            status: status(current),
        }),
        ServerEvent::InstallPlanned {
            id,
            project_id,
            items,
        } => Event::InstallPlanned(InstallPlannedEvent {
            id,
            project_id,
            items: items
                .into_iter()
                .map(|item| PlannedContent {
                    project_id: item.project_id,
                    title: item.title,
                    icon_url: item.icon_url,
                    version: item.version,
                })
                .collect(),
        }),
        ServerEvent::InstallProgress {
            id,
            project_id,
            done,
            total,
        } => Event::InstallProgress(InstallProgressEvent {
            id,
            project_id,
            done,
            total,
        }),
        ServerEvent::Backups { id } => Event::Backups(ServerChangedEvent { id }),
        ServerEvent::Tasks { id } => Event::Tasks(ServerChangedEvent { id }),
        ServerEvent::Players { id } => Event::Players(ServerChangedEvent { id }),
    }
}
