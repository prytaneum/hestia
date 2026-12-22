use std::time::Duration;

use api::events::Event;
use client::{ClientError, LocalDaemon};
use tauri::{AppHandle, Emitter, Manager};

const STATUS_EVENT: &str = "server:status";
const RECONNECT_DELAY: Duration = Duration::from_secs(5);

pub async fn forward(app: AppHandle) {
    loop {
        if let Err(error) = follow(&app).await {
            tracing::trace!(%error, "daemon events unavailable");
        }
        tokio::time::sleep(RECONNECT_DELAY).await;
    }
}

async fn follow(app: &AppHandle) -> Result<(), ClientError> {
    let mut events = app.state::<LocalDaemon>().events().await?;
    tracing::debug!("following daemon events");
    loop {
        let _ = match events.next().await? {
            Event::Status(event) => app.emit(STATUS_EVENT, event),
        };
    }
}
