use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use api::stats::{Stats, WatchStats};
use client::{Client, ClientError};
use tauri::State;
use tauri::ipc::Channel;
use tracing::Instrument;

use super::streams::Streams;
use crate::command::CommandResult;
use crate::daemon::Remotes;

const RECONNECT_DELAY: Duration = Duration::from_secs(5);

#[tauri::command]
#[tracing::instrument(
    level = "debug",
    skip(remotes, streams, on_stats),
    err(level = "warn", Debug)
)]
pub async fn watch_stats(
    remotes: State<'_, Remotes>,
    streams: State<'_, Streams>,
    remote: String,
    on_stats: Channel<Stats>,
) -> CommandResult<u32> {
    let client = remotes.client(&remote)?;
    let span = tracing::Span::current();
    let task = tauri::async_runtime::spawn(follow(client, on_stats).instrument(span));
    Ok(streams.add(task, None))
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(streams))]
pub async fn close_stream(streams: State<'_, Streams>, id: u32) -> CommandResult<()> {
    streams.close(id);
    Ok(())
}

async fn follow(client: Arc<Client>, on_stats: Channel<Stats>) {
    loop {
        let Err(error) = attend(&client, &on_stats).await;
        tracing::debug!(%error, "daemon stats unavailable");
        tokio::time::sleep(RECONNECT_DELAY).await;
    }
}

async fn attend(client: &Client, on_stats: &Channel<Stats>) -> Result<Infallible, ClientError> {
    let mut stats = client.open(&WatchStats {}).await?;
    loop {
        let _ = on_stats.send(stats.next().await?);
    }
}
