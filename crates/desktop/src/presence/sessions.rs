use chrono::{DateTime, Utc};
use minecraft::instance::{InstanceError, Instances, Place};
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast::error::RecvError;
use uuid::Uuid;

use super::Presence;
use super::card::Card;
use super::discord::Discord;
use super::settings::PresenceSettings;
use crate::instance::{ProcessEvent, Processes};

struct Session {
    id: Uuid,
    since: DateTime<Utc>,
    place: Place,
    covered: bool,
}

pub(super) async fn follow(app: AppHandle) {
    let discord = match Discord::start() {
        Ok(discord) => discord,
        Err(error) => {
            tracing::warn!(%error, "discord presence unavailable");
            return;
        }
    };
    let processes = app.state::<Processes>();
    let mut events = processes.subscribe();
    let mut settings = app.state::<Presence>().subscribe();
    let mut sessions: Vec<Session> = Vec::new();
    let mut shown = None;
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Ok(ProcessEvent::Started { id, since, detectable }) => {
                    sessions.retain(|session| session.id != id);
                    sessions.push(Session {
                        id,
                        since,
                        place: Place::Menu,
                        covered: detectable || has_discord_mod(&app, id).await,
                    });
                }
                Ok(ProcessEvent::Moved { id, place }) => {
                    if let Some(session) = sessions.iter_mut().find(|session| session.id == id) {
                        session.place = place;
                    }
                }
                Ok(ProcessEvent::Ended) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return,
            },
            changed = settings.changed() => if changed.is_err() {
                return;
            },
        }
        sessions.retain(|session| processes.is_running(session.id));
        let current = *settings.borrow_and_update();
        let card = match card(&app, &sessions, current).await {
            Ok(card) => card,
            Err(error) => {
                tracing::warn!(%error, "presence card unavailable");
                None
            }
        };
        if card != shown {
            discord.show(card.clone());
            shown = card;
        }
    }
}

async fn card(
    app: &AppHandle,
    sessions: &[Session],
    settings: PresenceSettings,
) -> Result<Option<Card>, InstanceError> {
    let Some(session) = sessions
        .iter()
        .max_by_key(|session| session.since)
        .filter(|session| settings.enabled && !session.covered)
    else {
        return Ok(None);
    };
    let instances = app.state::<Instances>();
    let instance = instances.get(session.id).await?;
    let pack = instances.pack(session.id).await?;
    Ok(Some(Card::new(
        &instance,
        pack.as_ref(),
        session.place,
        session.since,
        settings,
    )))
}

async fn has_discord_mod(app: &AppHandle, id: Uuid) -> bool {
    app.state::<Instances>()
        .has_discord_mod(id)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%id, %error, "mods could not be checked for discord presence");
            false
        })
}
