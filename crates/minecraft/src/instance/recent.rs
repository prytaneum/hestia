use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use ts_rs::TS;

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::{InstanceError, Instances};
use crate::content::Content;
use crate::game::QuickPlaySupport;
use crate::launch::client::QuickPlay;
use crate::loader::Loaders;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecentPlay {
    pub instance_id: Uuid,
    pub target: QuickPlay,
    pub name: String,
    pub icon: Option<String>,
    pub last_played: DateTime<Utc>,
}

impl Instances {
    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn recent(
        &self,
        content: &Content,
        loaders: &Loaders,
        instance: Option<Uuid>,
        limit: usize,
        per_instance: bool,
    ) -> Result<Vec<RecentPlay>, InstanceError> {
        let mut instances = self.list().await?;
        instances.retain(|item| instance.is_none_or(|id| item.id == id));
        let mut found = Vec::new();
        for instance in &instances {
            if let Err(error) = self.played(instance.id, content, &mut found).await {
                tracing::warn!(id = %instance.id, %error, "recent plays unavailable");
            }
        }
        found.sort_by_key(|play| Reverse(play.last_played));

        let games: HashMap<Uuid, &str> = instances
            .iter()
            .map(|instance| (instance.id, instance.game_version.as_str()))
            .collect();
        let mut known: HashMap<&str, Option<QuickPlaySupport>> = HashMap::new();
        let mut recent = Vec::new();
        let mut seen = HashSet::new();
        for play in found {
            if recent.len() == limit {
                break;
            }
            if per_instance && seen.contains(&play.instance_id) {
                continue;
            }
            let Some(game) = games.get(&play.instance_id).copied() else {
                continue;
            };
            let support = match known.get(game) {
                Some(support) => *support,
                None => {
                    let support = loaders
                        .quick_play(game)
                        .await
                        .inspect_err(|error| tracing::warn!(game, %error, "version unavailable"))
                        .ok();
                    known.insert(game, support);
                    support
                }
            };
            let playable = support.is_some_and(|support| match play.target {
                QuickPlay::World { .. } => support.world,
                QuickPlay::Server { .. } => support.server,
            });
            if playable {
                seen.insert(play.instance_id);
                recent.push(play);
            }
        }
        Ok(recent)
    }

    async fn played(
        &self,
        id: Uuid,
        content: &Content,
        found: &mut Vec<RecentPlay>,
    ) -> Result<(), InstanceError> {
        for (name, last_played) in content.world_dates(&self.dir(id)).await? {
            if let Some(last_played) = last_played {
                found.push(RecentPlay {
                    instance_id: id,
                    target: QuickPlay::World { name: name.clone() },
                    name,
                    icon: None,
                    last_played,
                });
            }
        }
        for server in self.servers(id).await? {
            if let Some(last_played) = server.last_joined {
                found.push(RecentPlay {
                    instance_id: id,
                    target: QuickPlay::Server {
                        address: server.address,
                    },
                    name: server.name,
                    icon: server.icon,
                    last_played,
                });
            }
        }
        Ok(())
    }
}
