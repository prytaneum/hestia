use std::path::{Path, PathBuf};

use md5::{Digest, Md5};
use uuid::{Builder, Uuid};

use super::history;
use super::lists::{Entry, List};
use super::settings::{Settings, WHITELIST};
use crate::core::properties::Properties;
use crate::server::ServerError;
use crate::server::files::relative;
use crate::server::players::roll::Roll;
use crate::server::players::{Player, PlayerChange, PlayerDetails};
use crate::server::properties::PropertiesFiles;

pub(in crate::server::players) struct JavaPlayers {
    root: PathBuf,
    world: PathBuf,
    settings: Settings,
}

impl JavaPlayers {
    pub(in crate::server::players) fn new(
        root: PathBuf,
        level: &str,
        properties: &Properties,
    ) -> Result<Self, ServerError> {
        Ok(Self {
            world: root.join(relative(level)?),
            settings: Settings::of(properties),
            root,
        })
    }

    pub(in crate::server::players) fn whitelist(&self) -> bool {
        self.settings.whitelist
    }

    pub(in crate::server::players) fn max_players(&self) -> u32 {
        self.settings.max_players
    }

    pub(in crate::server::players) fn online_mode(&self) -> bool {
        self.settings.online_mode
    }

    pub(in crate::server::players) async fn roll(&self) -> Result<Roll, ServerError> {
        let mut roll = Roll::default();
        for entry in self.read(List::Seen).await? {
            roll.player(entry.uuid, &entry.name);
        }
        for entry in self.read(List::Operators).await? {
            roll.player(entry.uuid, &entry.name).operator = true;
        }
        for entry in self.read(List::Whitelist).await? {
            roll.player(entry.uuid, &entry.name).whitelisted = true;
        }
        for entry in self.read(List::Bans).await? {
            roll.player(entry.uuid, &entry.name).ban = entry.ban();
        }
        Ok(roll)
    }

    pub(in crate::server::players) async fn with_last_seen(
        &self,
        players: Vec<Player>,
    ) -> Vec<Player> {
        history::with_last_seen(&self.world, players).await
    }

    pub(in crate::server::players) async fn details(&self, uuid: Uuid) -> PlayerDetails {
        history::details(&self.world, uuid).await
    }

    pub(in crate::server::players) async fn reflects(
        &self,
        change: &PlayerChange,
        uuid: Option<Uuid>,
        name: &str,
    ) -> Result<bool, ServerError> {
        let Some((list, listed)) = outcome(change) else {
            return Ok(false);
        };
        let entries = self.read(list).await?;
        let found = entries
            .iter()
            .any(|entry| entry.is(uuid, name) && !entry.has_expired());
        Ok(found == listed)
    }

    pub(in crate::server::players) async fn has_expired_ban(
        &self,
        uuid: Option<Uuid>,
        name: &str,
    ) -> Result<bool, ServerError> {
        let bans = self.read(List::Bans).await?;
        Ok(bans
            .iter()
            .any(|ban| ban.is(uuid, name) && ban.has_expired()))
    }

    pub(in crate::server::players) async fn apply(
        &self,
        change: &PlayerChange,
        uuid: Uuid,
        name: &str,
    ) -> Result<(), ServerError> {
        let Some((list, listed)) = outcome(change) else {
            return Err(ServerError::NotRunning);
        };
        let entry = listed.then(|| {
            let name = name.to_owned();
            match change {
                PlayerChange::Op => Entry::operator(uuid, name, self.settings.operator_level),
                PlayerChange::Ban { reason } => Entry::banned(uuid, name, reason.clone()),
                _ => Entry::plain(uuid, name),
            }
        });
        if listed && !self.settings.online_mode {
            let seen = Entry::seen(uuid, name.to_owned());
            self.replace(List::Seen, uuid, name, Some(seen)).await?;
        }
        self.replace(list, uuid, name, entry).await
    }

    async fn replace(
        &self,
        list: List,
        uuid: Uuid,
        name: &str,
        entry: Option<Entry>,
    ) -> Result<(), ServerError> {
        let mut entries = list.read(&self.root).await?;
        let listed = |known: &Entry| known.uuid == Some(uuid) && !known.has_expired();
        if entry.is_some() && entries.iter().any(listed) {
            return Ok(());
        }
        entries.retain(|entry| !entry.is(Some(uuid), name));
        entries.extend(entry);
        list.write(&self.root, &entries).await
    }

    async fn read(&self, list: List) -> Result<Vec<Entry>, ServerError> {
        let mut entries = list.read(&self.root).await?;
        entries.retain(|entry| !entry.name.is_empty() && self.settings.accepts(entry.uuid));
        Ok(entries)
    }
}

fn outcome(change: &PlayerChange) -> Option<(List, bool)> {
    match change {
        PlayerChange::Op => Some((List::Operators, true)),
        PlayerChange::Deop => Some((List::Operators, false)),
        PlayerChange::Allow => Some((List::Whitelist, true)),
        PlayerChange::Disallow => Some((List::Whitelist, false)),
        PlayerChange::Ban { .. } => Some((List::Bans, true)),
        PlayerChange::Pardon => Some((List::Bans, false)),
        PlayerChange::Kick { .. } => None,
    }
}

pub(in crate::server::players) fn offline_uuid(name: &str) -> Uuid {
    let digest = Md5::digest(format!("OfflinePlayer:{name}"));
    Builder::from_md5_bytes(digest.into()).into_uuid()
}

pub(in crate::server::players) async fn set_whitelist(
    properties: &PropertiesFiles,
    root: &Path,
    enabled: bool,
    rewrite: impl Future<Output = Result<(), ServerError>>,
) -> Result<(), ServerError> {
    properties
        .edit_over(root, rewrite, |properties| {
            properties.set(WHITELIST, &enabled.to_string());
        })
        .await
}
