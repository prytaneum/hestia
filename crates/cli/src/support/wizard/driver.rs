//! Answers the wizard's requests over the daemon and injects the replies back
//! as app events.

use client::proto::error::EntryKind;
use client::proto::game::{ConfigEntry, Edition, GameVersion, ProvisionProgress};
use client::proto::instance::InstanceInfo;
use client::proto::server::{ServerCreateParams, ServerDone};
use client::Client;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub(super) enum Request {
    Versions { edition: Edition, flavor: String },
    CreateServer(Box<ServerCreateParams>),
    CreateInstance(Box<InstanceCreate>),
}

pub(super) struct InstanceCreate {
    pub name: String,
    pub flavor: String,
    pub version: String,
    pub loader: Option<String>,
    pub config: Vec<ConfigEntry>,
}

pub(super) enum AppEvent {
    Versions {
        edition: Edition,
        flavor: String,
        versions: Vec<GameVersion>,
    },
    Progress(ProvisionProgress),
    ServerCreated(Box<ServerDone>),
    InstanceCreated(Box<InstanceInfo>),
    Failed {
        message: String,
    },
}

pub(super) async fn drive(
    client: &Client,
    kind: EntryKind,
    mut requests: UnboundedReceiver<Request>,
    events: UnboundedSender<AppEvent>,
) {
    while let Some(request) = requests.recv().await {
        let event = match request {
            Request::Versions { edition, flavor } => client
                .entry()
                .versions(kind, edition, &flavor)
                .await
                .map(|versions| AppEvent::Versions {
                    edition,
                    flavor,
                    versions,
                }),
            Request::CreateServer(params) => {
                let progress = events.clone();
                client
                    .server()
                    .create(*params, move |p| {
                        let _ = progress.send(AppEvent::Progress(p.clone()));
                    })
                    .await
                    .map(|done| AppEvent::ServerCreated(Box::new(done)))
            }
            Request::CreateInstance(create) => client
                .instance()
                .create(
                    &create.name,
                    &create.flavor,
                    &create.version,
                    create.loader.clone(),
                    create.config.clone(),
                )
                .await
                .map(|info| AppEvent::InstanceCreated(Box::new(info))),
        }
        .unwrap_or_else(|e| AppEvent::Failed {
            message: e.to_string(),
        });
        if events.send(event).is_err() {
            break;
        }
    }
}
