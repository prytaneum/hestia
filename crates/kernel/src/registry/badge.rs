use proto::error::IoOp;
use proto::plugin::{PageSlot, PluginBadge, PluginState};

use super::{find, Kind, Plugins};
use crate::error::PluginError;
use crate::runtime::{Badge, GuestError};

impl Plugins {
    pub async fn badges(&self) -> Result<Vec<PluginBadge>, PluginError> {
        let enabled: Vec<String> = self
            .slots()
            .iter()
            .filter(|slot| {
                slot.state == PluginState::Enabled && matches!(slot.kind, Kind::Guest(_))
            })
            .map(|slot| slot.id().to_owned())
            .collect();
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || {
            enabled
                .into_iter()
                .flat_map(|plugin| {
                    store
                        .badges(&plugin)
                        .into_iter()
                        .map(move |(page, count)| PluginBadge {
                            plugin: plugin.clone(),
                            page,
                            count,
                        })
                        .collect::<Vec<_>>()
                })
                .collect()
        })
        .await
        .map_err(|error| PluginError::io(IoOp::Read, error))
    }

    /// Whether the stored badges changed. A count of zero clears.
    pub fn set_badge(
        &self,
        id: &str,
        page: &str,
        badge: Option<Badge>,
    ) -> Result<bool, GuestError> {
        let declared = {
            let slots = self.slots();
            let Ok(index) = find(&slots, id) else {
                return Err(GuestError::NotFound(id.to_owned()));
            };
            match &slots[index].kind {
                Kind::Guest(guest) => guest
                    .contributes
                    .pages
                    .iter()
                    .any(|declared| declared.slot == PageSlot::Nav && declared.id == page),
                Kind::Builtin(_) => false,
            }
        };
        if !declared {
            return Err(GuestError::Invalid("page".into()));
        }
        let shown = match badge {
            Some(Badge::Dot) => Some(None),
            Some(Badge::Count(count)) if count > 0 => Some(Some(count)),
            _ => None,
        };
        let changed = self.store.amend_badges(id, |badges| match shown {
            Some(count) => {
                badges.insert(page.to_owned(), count);
            }
            None => {
                badges.remove(page);
            }
        });
        changed.map_err(|error| {
            tracing::warn!(plugin = id, %error, "cannot store the badge");
            GuestError::Failed("badge".into())
        })
    }

    pub(in crate::registry) async fn keep_badges(&self, id: &str, pages: Vec<String>) {
        let (store, owned) = (self.store.clone(), id.to_owned());
        let kept = tokio::task::spawn_blocking(move || {
            store.amend_badges(&owned, |badges| {
                badges.retain(|page, _| pages.contains(page))
            })
        })
        .await;
        match kept {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => tracing::warn!(plugin = id, %error, "cannot trim the badges"),
            Err(error) => tracing::warn!(plugin = id, %error, "cannot trim the badges"),
        }
    }
}
