use std::collections::VecDeque;

use api::servers::{InstallServer, LogSource, RestartServer, Server, ServerStatus, StartServer};
use client::{Client, ClientError};

use super::feed::Feed;
use crate::app::App;
use crate::ui::{Progress, log_line};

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

pub async fn install(app: &App, server: String) -> Result<(), ClientError> {
    let client = app.client()?;
    let route = InstallServer {
        server: server.clone(),
    };
    preparing(app, &client, &server, client.send(&route, &())).await
}

pub async fn installed(app: &App, client: &Client, server: &str) -> Result<(), ClientError> {
    let feed = Feed::open(client, server, 0).await?;
    settled(app, feed).await?;
    Ok(())
}

pub async fn preparing(
    app: &App,
    client: &Client,
    server: &str,
    request: impl Future<Output = Result<Server, ClientError>>,
) -> Result<(), ClientError> {
    let mut feed = Feed::open(client, server, 0).await?;
    feed.next().await?;
    request.await?;
    settled(app, feed).await?;
    Ok(())
}

async fn until_running(app: &App, feed: Feed, name: &str) -> Result<(), ClientError> {
    let outcome = if settled(app, feed).await? {
        "is running"
    } else {
        "was stopped before it was ready"
    };
    app.output.note(format_args!("{name} {outcome}"));
    Ok(())
}

async fn settled(app: &App, mut feed: Feed) -> Result<bool, ClientError> {
    let progress = app.output.progress();
    let mut begun = false;
    let mut tail = VecDeque::with_capacity(FAILURE_TAIL);
    loop {
        let logs = feed.next().await?;
        let failed = matches!(logs.status, ServerStatus::Failed { .. });
        for line in logs.lines {
            if line.source == LogSource::Hestia {
                if !failed {
                    progress.note(line.text);
                }
                continue;
            }
            if tail.len() == FAILURE_TAIL {
                tail.pop_front();
            }
            tail.push_back(line);
        }
        match logs.status {
            ServerStatus::Running if !begun => {}
            ServerStatus::Running => return Ok(true),
            ServerStatus::Stopped => return Ok(false),
            ServerStatus::Failed { error } => {
                for line in &tail {
                    progress.note(log_line(line));
                }
                return Err(ClientError::Daemon { payload: error });
            }
            status => {
                begun = true;
                show(&progress, &status);
            }
        }
    }
}

fn show(progress: &Progress, status: &ServerStatus) {
    match status {
        ServerStatus::Copying { done, total } => progress.bytes("Copying files", *done, *total),
        ServerStatus::Java { done, total } => progress.bytes("Installing Java", *done, *total),
        ServerStatus::Downloading { done, total } => progress.bytes("Downloading", *done, *total),
        ServerStatus::Processing => progress.stage("Installing"),
        ServerStatus::Starting => progress.stage("Starting"),
        ServerStatus::Stopping => progress.stage("Stopping"),
        _ => progress.stage("Resolving"),
    }
}
