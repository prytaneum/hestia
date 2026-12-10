//! Reaching the daemon. No command spawns one implicitly.

use std::time::Duration;

use anyhow::{Context, Result};
use client::Client;

use crate::ui::failure::DaemonNotRunning;
use crate::ui::Spinner;

const STOP_WAIT: Duration = Duration::from_secs(30);

pub async fn connect() -> Result<Client> {
    let _spinner = Spinner::start("connecting to the daemon");
    connect_running().await
}

/// [`connect`] without a spinner, for callers that treat "not running" as normal.
pub async fn connect_running() -> Result<Client> {
    Client::connect().await.context(DaemonNotRunning)
}

/// Explicitly start the daemon and connect.
pub async fn start() -> Result<Client> {
    let _spinner = Spinner::start("starting the daemon");
    Client::start().await.context("cannot start the daemon")
}

/// Wait for a daemon that was asked to stop to go, so a following [`start`]
/// cannot reach it on its way out.
pub async fn await_stopped(client: &Client) -> Result<()> {
    let _spinner = Spinner::start("waiting for the daemon to stop");
    tokio::time::timeout(STOP_WAIT, client.session().closed())
        .await
        .context("the daemon did not stop")
}
