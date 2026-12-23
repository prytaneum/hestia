use std::convert::Infallible;

use api::events::{Event, WatchEvents};
use api::system::GetVersion;
use client::{Client, ClientError};
use common::error::ErrorPayload;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use super::remotes::{Link, Remotes};
use super::session::Session;

const STATUS_EVENT: &str = "server:status";
const INSTALL_PLANNED_EVENT: &str = "server:install-planned";
const INSTALL_PROGRESS_EVENT: &str = "server:install-progress";
const BACKUPS_EVENT: &str = "server:backups";
const TASKS_EVENT: &str = "server:tasks";
const PLAYERS_EVENT: &str = "server:players";

#[derive(Clone, Serialize, TS)]
pub struct Sourced<'a, T> {
    remote: &'a str,
    #[serde(flatten)]
    event: T,
}

pub async fn follow(app: AppHandle, remote: String, mut session: Session) {
    loop {
        let Err(error) = attend(&app, &remote, session.client()).await;
        tracing::trace!(%remote, %error, "daemon events unavailable");
        let error = ErrorPayload::of(&error);
        app.state::<Remotes>()
            .set_link(&app, &remote, Link::Unreachable { error });
        if !session.wait().await {
            return;
        }
    }
}

async fn attend(app: &AppHandle, remote: &str, client: &Client) -> Result<Infallible, ClientError> {
    let version = client.send(&GetVersion {}, &()).await?;
    let mut events = client.open(&WatchEvents {}).await?;
    tracing::debug!(%remote, "following daemon events");
    app.state::<Remotes>()
        .set_link(app, remote, Link::Connected { version });
    loop {
        let _ = match events.next().await? {
            Event::Status(event) => app.emit(STATUS_EVENT, Sourced { remote, event }),
            Event::InstallPlanned(event) => {
                app.emit(INSTALL_PLANNED_EVENT, Sourced { remote, event })
            }
            Event::InstallProgress(event) => {
                app.emit(INSTALL_PROGRESS_EVENT, Sourced { remote, event })
            }
            Event::Backups(event) => app.emit(BACKUPS_EVENT, Sourced { remote, event }),
            Event::Tasks(event) => app.emit(TASKS_EVENT, Sourced { remote, event }),
            Event::Players(event) => app.emit(PLAYERS_EVENT, Sourced { remote, event }),
        };
    }
}
