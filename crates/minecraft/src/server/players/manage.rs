use std::convert::Infallible;
use std::time::Duration;

use chrono::DateTime;
use common::text::label;
use db::daemon::ServerRecord;
use tokio::time::{MissedTickBehavior, interval, sleep, timeout};
use uuid::Uuid;

use super::java::{self, JavaPlayers};
use super::roll::Roll;
use super::{PlayerChange, PlayerDetails, Players};
use crate::server::session::Session;
use crate::server::shim::CommandOutcome;
use crate::server::{ServerError, ServerEvent, ServerManager, ServerStatus};

const MAX_NAME_CHARS: usize = 32;
const MAX_REASON_CHARS: usize = 256;
const LISTS_POLL: Duration = Duration::from_secs(2);
const ANSWER_POLL: Duration = Duration::from_millis(50);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);

struct Identity {
    uuid: Option<Uuid>,
    name: String,
}

impl PlayerChange {
    fn checked(self) -> Result<Self, ServerError> {
        let check = |reason: Option<String>| {
            reason
                .filter(|reason| !reason.trim().is_empty())
                .map(|reason| label(&reason, MAX_REASON_CHARS).ok_or(ServerError::InvalidReason))
                .transpose()
        };
        Ok(match self {
            Self::Ban { reason } => Self::Ban {
                reason: check(reason)?,
            },
            Self::Kick { reason } => Self::Kick {
                reason: check(reason)?,
            },
            change => change,
        })
    }
}

impl ServerManager {
    pub async fn players(&self, server: &str) -> Result<Players, ServerError> {
        let record = self.find(server).await?;
        let files = self.player_files(&record).await?;
        let players = self.roll(record.id, &files).await?.into_players();
        let mut players = files.with_last_seen(players).await;
        players.retain(|player| {
            player.online_since.is_some()
                || player.last_seen.is_some()
                || player.operator
                || player.whitelisted
                || player.ban.is_some()
        });
        Ok(Players {
            tracked: self.session(record.id).online().is_some(),
            whitelist: files.whitelist(),
            max: files.max_players(),
            players,
        })
    }

    pub async fn player(&self, server: &str, name: &str) -> Result<PlayerDetails, ServerError> {
        let record = self.find(server).await?;
        let files = self.player_files(&record).await?;
        let roll = self.roll(record.id, &files).await?;
        let player = roll
            .find(name)
            .ok_or_else(|| ServerError::UnknownPlayer(name.to_owned()))?;
        Ok(match player.uuid {
            Some(uuid) => files.details(uuid).await,
            None => PlayerDetails::default(),
        })
    }

    #[tracing::instrument(skip(self))]
    pub async fn change_player(
        &self,
        server: &str,
        name: &str,
        change: PlayerChange,
    ) -> Result<(), ServerError> {
        let change = change.checked()?;
        let name = valid_name(name)?;
        let record = self.find(server).await?;
        let _turn = self.player_turns.acquire(&record.id).await;
        let session = self.session(record.id);
        match session.status() {
            ServerStatus::Running => self.order(&record, &session, name, &change).await?,
            status if status.is_active() => return Err(ServerError::Busy),
            _ => {
                let files = self.player_files(&record).await?;
                let player = self.identify(record.id, &files, name).await?;
                let uuid = player
                    .uuid
                    .ok_or_else(|| ServerError::UnknownPlayer(player.name.clone()))?;
                let _hold = self.hold(record.id).await?;
                files.apply(&change, uuid, &player.name).await?;
            }
        }
        self.emit(ServerEvent::Players { id: record.id });
        tracing::info!("player changed");
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_whitelist(&self, server: &str, enabled: bool) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        let _turn = self.player_turns.acquire(&record.id).await;
        let session = self.session(record.id);
        let root = self.dir(record.id);
        match session.status() {
            ServerStatus::Running => {
                let commands = &self.profile(&record)?.commands;
                let command = java::commands::whitelist(commands.namespace, enabled);
                let switch = async {
                    let confirms = |line: &str| (commands.is_whitelist)(line, enabled);
                    match answer(session.execute(command, confirms)).await?? {
                        CommandOutcome::Done | CommandOutcome::Refused(_) => Ok(()),
                        _ => Err(ServerError::NotApplied),
                    }
                };
                java::set_whitelist(&self.properties, &root, enabled, switch).await?;
            }
            status if status.is_active() => return Err(ServerError::Busy),
            _ => {
                let _hold = self.hold(record.id).await?;
                java::set_whitelist(&self.properties, &root, enabled, async { Ok(()) }).await?;
            }
        }
        self.emit(ServerEvent::Players { id: record.id });
        tracing::info!("whitelist changed");
        Ok(())
    }

    pub(in crate::server) async fn watch_player_lists(&self, id: Uuid) -> Infallible {
        let root = self.dir(id);
        let mut ticks = interval(LISTS_POLL);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let mut known = java::modified(&root).await;
        loop {
            ticks.tick().await;
            let modified = java::modified(&root).await;
            if known != modified {
                known = modified;
                self.emit(ServerEvent::Players { id });
            }
        }
    }

    async fn order(
        &self,
        record: &ServerRecord,
        session: &Session,
        name: &str,
        change: &PlayerChange,
    ) -> Result<(), ServerError> {
        let files = self.player_files(record).await?;
        let namespace = self.profile(record)?.commands.namespace;
        if let PlayerChange::Kick { .. } = change {
            let online = session.online().unwrap_or_default();
            let name = online
                .keys()
                .find(|player| player.eq_ignore_ascii_case(name))
                .ok_or_else(|| ServerError::PlayerOffline(name.to_owned()))?;
            session.command(java::commands::change(namespace, change, name))?;
            return left(session, name).await;
        }
        let player = match self.identify(record.id, &files, name).await {
            Err(ServerError::Profiles(error)) => {
                tracing::warn!(%error, "leaving the player lookup to the server");
                Identity {
                    uuid: None,
                    name: name.to_owned(),
                }
            }
            player => player?,
        };
        let command = |change| java::commands::change(namespace, change, &player.name);
        if matches!(change, PlayerChange::Ban { .. })
            && files.has_expired_ban(player.uuid, &player.name).await?
        {
            session.command(command(&PlayerChange::Pardon))?;
        }
        session.command(command(change))?;
        let applied = async {
            while !files.reflects(change, player.uuid, &player.name).await? {
                sleep(ANSWER_POLL).await;
            }
            Ok::<_, ServerError>(())
        };
        answer(applied).await??;
        match change {
            PlayerChange::Ban { .. } => left(session, &player.name).await,
            _ => Ok(()),
        }
    }

    async fn identify(
        &self,
        id: Uuid,
        files: &JavaPlayers,
        name: &str,
    ) -> Result<Identity, ServerError> {
        let roll = self.roll(id, files).await?;
        if let Some(player) = roll.find(name)
            && player.uuid.is_some()
        {
            return Ok(Identity {
                uuid: player.uuid,
                name: player.name.clone(),
            });
        }
        if !files.online_mode() {
            return Ok(Identity {
                uuid: Some(java::offline_uuid(name)),
                name: name.to_owned(),
            });
        }
        let profile = self
            .profiles
            .find(name)
            .await?
            .ok_or_else(|| ServerError::UnknownPlayer(name.to_owned()))?;
        Ok(Identity {
            uuid: Some(profile.uuid),
            name: profile.name,
        })
    }

    async fn roll(&self, id: Uuid, files: &JavaPlayers) -> Result<Roll, ServerError> {
        let mut roll = files.roll().await?;
        for (name, since) in self.session(id).online().unwrap_or_default() {
            roll.player(None, &name).online_since = i64::try_from(since)
                .ok()
                .and_then(DateTime::from_timestamp_millis);
        }
        Ok(roll)
    }

    async fn player_files(&self, record: &ServerRecord) -> Result<JavaPlayers, ServerError> {
        let root = self.dir(record.id);
        let level = self.level(&root).await?;
        let properties = self.properties.read(&root).await?;
        let properties = self.with_defaults(record, properties).await?;
        JavaPlayers::new(root, &level, &properties)
    }
}

fn valid_name(name: &str) -> Result<&str, ServerError> {
    let valid = !name.is_empty()
        && name.chars().count() <= MAX_NAME_CHARS
        && !name.starts_with('@')
        && !name.contains(|c: char| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\''));
    if valid {
        Ok(name)
    } else {
        Err(ServerError::InvalidPlayerName)
    }
}

async fn left(session: &Session, player: &str) -> Result<(), ServerError> {
    answer(session.gone(player)).await
}

async fn answer<T>(applied: impl Future<Output = T>) -> Result<T, ServerError> {
    timeout(ANSWER_TIMEOUT, applied)
        .await
        .map_err(|_| ServerError::NotApplied)
}
