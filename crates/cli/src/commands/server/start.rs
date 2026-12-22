use std::collections::VecDeque;

use api::servers::{LogSource, RestartServer, ServerStatus, StartServer};
use client::ClientError;

use super::feed::Feed;
use crate::app::App;
use crate::ui::log_line;

const FAILURE_TAIL: usize = 20;

pub async fn run(app: &App, server: String) -> Result<(), ClientError> {
    let client = app.client()?;
    let mut feed = Feed::open(&client, &server, 0).await?;
    feed.next().await?;
    let server = client.send(&StartServer { server }, &()).await?;
    until_running(app, feed, &server.name).await
}

pub async fn restart(app: &App, server: String) -> Result<(), ClientError> {
    let client = app.client()?;
    let mut feed = Feed::open(&client, &server, 0).await?;
    feed.next().await?;
    let server = client.send(&RestartServer { server }, &()).await?;
    app.output
        .note(format_args!("Restarting {}...", server.name));
    until_running(app, feed, &server.name).await
}

async fn until_running(app: &App, mut feed: Feed, name: &str) -> Result<(), ClientError> {
    let mut begun = false;
    let mut tail = VecDeque::with_capacity(FAILURE_TAIL);
    loop {
        let logs = feed.next().await?;
        let failed = matches!(logs.status, ServerStatus::Failed { .. });
        for line in logs.lines {
            if line.source == LogSource::Hestia {
                if !failed {
                    app.output.note(line.text);
                }
                continue;
            }
            if tail.len() == FAILURE_TAIL {
                tail.pop_front();
            }
            tail.push_back(line);
        }
        match logs.status {
            ServerStatus::Preparing | ServerStatus::Starting | ServerStatus::Stopping => {
                begun = true;
            }
            ServerStatus::Running if !begun => {}
            ServerStatus::Running => {
                app.output.note(format_args!("{name} is running"));
                return Ok(());
            }
            ServerStatus::Stopped => {
                app.output
                    .note(format_args!("{name} was stopped before it was ready"));
                return Ok(());
            }
            ServerStatus::Failed { error } => {
                for line in &tail {
                    app.output.note(log_line(line));
                }
                return Err(ClientError::Daemon { payload: error });
            }
        }
    }
}
