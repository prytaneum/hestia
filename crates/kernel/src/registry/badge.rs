use proto::error::IoOp;
use proto::plugin::{PageSlot, PluginBadge, PluginState};

use super::guests::Guest;
use super::{blocking, find, Kind, Plugins};
use crate::error::PluginError;
use crate::runtime::Badge;

pub(super) fn nav_pages(guest: &Guest) -> Vec<String> {
    guest
        .contributes
        .pages
        .iter()
        .filter(|page| page.slot == PageSlot::Nav)
        .map(|page| page.id.clone())
        .collect()
}

impl Plugins {
    pub async fn badges(&self) -> Result<Vec<PluginBadge>, PluginError> {
        let shown =
            self.guests(|guest, state| state == PluginState::Enabled && guest.loaded().is_some());
        let store = self.store.clone();
        blocking(IoOp::Read, move || {
            shown
                .iter()
                .flat_map(|guest| {
                    let nav = nav_pages(guest);
                    store
                        .badges(&guest.id)
                        .into_iter()
                        .filter(|(page, _)| nav.contains(page))
                        .map(|(page, count)| PluginBadge {
                            plugin: guest.id.clone(),
                            page,
                            count,
                        })
                        .collect::<Vec<_>>()
                })
                .collect()
        })
        .await
    }

    /// Whether the stored badges changed. A count of zero clears.
    pub async fn set_badge(
        &self,
        id: &str,
        page: &str,
        badge: Option<Badge>,
    ) -> Result<bool, PluginError> {
        {
            let slots = self.slots();
            let slot = &slots[find(&slots, id)?];
            if slot.state != PluginState::Enabled {
                return Err(PluginError::NotEnabled(id.to_owned()));
            }
            let declared = match &slot.kind {
                Kind::Guest(guest) => nav_pages(guest).iter().any(|nav| nav == page),
                Kind::Builtin(_) => false,
            };
            if !declared {
                return Err(PluginError::Arguments("page".into()));
            }
        }
        let shown = match badge {
            Some(Badge::Dot) => Some(None),
            Some(Badge::Count(count)) if count > 0 => Some(Some(count)),
            _ => None,
        };
        let (store, owned, page) = (self.store.clone(), id.to_owned(), page.to_owned());
        let changed = blocking(IoOp::Write, move || {
            store.amend_badges(&owned, |badges| match shown {
                Some(count) => {
                    badges.insert(page, count);
                }
                None => {
                    badges.remove(&page);
                }
            })
        })
        .await??;
        // A disable marks the plugin disabled before it clears the badges, so one that landed while
        // this write was in flight is seen here and the write is undone, whichever cleared first.
        if !self.is_enabled(id) {
            self.keep_badges(id, Vec::new()).await;
            return Err(PluginError::NotEnabled(id.to_owned()));
        }
        Ok(changed)
    }

    pub(in crate::registry) fn clear_badges(&self, id: &str) {
        let (store, owned) = (self.store.clone(), id.to_owned());
        let clear = move || {
            if let Err(error) = store.amend_badges(&owned, |badges| badges.clear()) {
                tracing::warn!(plugin = owned.as_str(), %error, "cannot clear the badges");
            }
        };
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                runtime.spawn_blocking(clear);
            }
            Err(_) => clear(),
        }
    }

    pub(in crate::registry) async fn keep_badges(&self, id: &str, pages: Vec<String>) {
        let (store, owned) = (self.store.clone(), id.to_owned());
        let kept = blocking(IoOp::Write, move || {
            store.amend_badges(&owned, |badges| {
                badges.retain(|page, _| pages.contains(page))
            })
        })
        .await;
        if let Err(error) = kept.and_then(|amended| amended) {
            tracing::warn!(plugin = id, %error, "cannot trim the badges");
        }
    }
}
