use std::time::Duration;

use api::stats::{Stats, WatchStats};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use tokio::time::{MissedTickBehavior, interval};

use crate::error::ApiError;
use crate::middleware::{Access, is_paired};
use crate::router::{Ctx, Routes};
use crate::sampler::Sampler;
use crate::socket::emit;

const INTERVAL: Duration = Duration::from_secs(1);

pub fn register(routes: &mut Routes) {
    routes.socket(Access::Paired, open);
}

async fn open(ctx: Ctx, _: WatchStats, upgrade: WebSocketUpgrade) -> Result<Response, ApiError> {
    let sampler = Sampler::new(ctx.state.home().root().to_owned())?;
    Ok(upgrade.on_upgrade(move |socket| async move {
        if let Err(error) = watch(ctx, sampler, socket).await {
            tracing::debug!(%error, "stats connection lost");
        }
    }))
}

async fn watch(ctx: Ctx, sampler: Sampler, mut socket: WebSocket) -> Result<(), axum::Error> {
    let mut ticks = interval(INTERVAL);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    ticks.tick().await;
    let (mut sampler, _) = sample(&ctx, sampler).await?;
    while is_paired(&ctx.state, &ctx.peer) {
        tokio::select! {
            _ = ticks.tick() => {
                let (next, stats) = sample(&ctx, sampler).await?;
                sampler = next;
                if !is_paired(&ctx.state, &ctx.peer) {
                    break;
                }
                emit(&mut socket, &stats).await?;
            }
            message = socket.recv() => match message.transpose()? {
                Some(Message::Close(_)) | None => break,
                Some(_) => {}
            },
        }
    }
    Ok(())
}

async fn sample(ctx: &Ctx, mut sampler: Sampler) -> Result<(Sampler, Stats), axum::Error> {
    let servers = ctx
        .state
        .servers()
        .processes()
        .await
        .map_err(axum::Error::new)?;
    tokio::task::spawn_blocking(move || {
        let stats = sampler.sample(servers);
        (sampler, stats)
    })
    .await
    .map_err(axum::Error::new)
}
