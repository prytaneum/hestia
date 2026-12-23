use std::collections::HashMap;

use uuid::Uuid;

use super::Player;

#[derive(Default)]
pub(super) struct Roll {
    players: Vec<Player>,
    by_uuid: HashMap<Uuid, usize>,
    by_name: HashMap<String, usize>,
}

impl Roll {
    pub(super) fn player(&mut self, uuid: Option<Uuid>, name: &str) -> &mut Player {
        let key = name.to_lowercase();
        let known = uuid
            .and_then(|uuid| self.by_uuid.get(&uuid))
            .or_else(|| self.by_name.get(&key))
            .copied();
        let index = known.unwrap_or_else(|| {
            self.players.push(Player {
                uuid,
                name: name.to_owned(),
                ..Player::default()
            });
            self.by_name.insert(key, self.players.len() - 1);
            self.players.len() - 1
        });
        if let Some(uuid) = uuid {
            self.by_uuid.entry(uuid).or_insert(index);
        }
        let player = &mut self.players[index];
        player.uuid = player.uuid.or(uuid);
        player
    }

    pub(super) fn find(&self, name: &str) -> Option<&Player> {
        let index = self.by_name.get(&name.to_lowercase())?;
        self.players.get(*index)
    }

    pub(super) fn into_players(self) -> Vec<Player> {
        self.players
    }
}
