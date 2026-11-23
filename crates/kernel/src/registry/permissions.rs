use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use proto::error::IoOp;
use proto::image::ImageFetchResult;
use proto::plugin::{EntryScope, InstalledGrant, PluginIcon, PluginInfo};

use super::guests::Guest;
use super::{find, info, Kind, Plugins};
use crate::entries::Entries;
use crate::error::{PackageError, PluginError};
use crate::grant::{self, GrantError};
use crate::icon::Icon;

impl Plugins {
    /// Relinks at once: a revoked interface answers `denied` from the next call. A revoke halts
    /// the plugin's running commands; a grant is refused while it has work running. A call in
    /// flight keeps the link it began with.
    pub async fn set_permission(
        &self,
        id: &str,
        permission: &str,
        on: bool,
    ) -> Result<PluginInfo, PluginError> {
        let _changing = self.changing().await;
        let old = self.listed(id)?;
        let record = self
            .store
            .record(id)
            .ok_or_else(|| PluginError::NotFound(id.to_owned()))?;
        if !record
            .grant
            .permissions
            .iter()
            .any(|granted| granted.optional && granted.permission == permission)
        {
            return Err(PackageError::Grant(GrantError::NotOptional(permission.to_owned())).into());
        }
        let before = record.choice.optional;
        if before.iter().any(|held| held == permission) != on {
            if on && self.running.any(id) {
                return Err(PluginError::Busy(id.to_owned()));
            }
            let mut after = before.clone();
            match on {
                true => after.push(permission.to_owned()),
                false => after.retain(|held| held != permission),
            }
            self.save_optional(id, after).await?;
            if !on {
                self.running.halt(id);
            }
            match self.load_guest(id, Some(old.entries.clone())).await {
                Ok(guest) => {
                    let guest = Arc::new(guest);
                    self.place(id, guest.clone(), None)?;
                    self.redescribe(&guest).await;
                }
                Err(error) => {
                    self.save_optional(id, before).await?;
                    return Err(error);
                }
            }
            tracing::info!(
                plugin = id,
                permission,
                granted = on,
                "optional permission changed"
            );
        }
        let slots = self.slots();
        Ok(info(&slots[find(&slots, id)?]))
    }

    pub async fn installed_grant(&self, id: &str) -> Result<InstalledGrant, PluginError> {
        let guest = self.listed(id)?;
        if guest.loaded.is_some() {
            return Ok(InstalledGrant {
                grant: guest.grant.clone(),
                granted: guest.granted.clone(),
                signer: guest.signer.clone(),
            });
        }
        let (store, plugin) = (self.store.clone(), id.to_owned());
        let record = tokio::task::spawn_blocking(move || store.read_record(&plugin))
            .await
            .map_err(|error| PluginError::io(IoOp::Read, error))??;
        let granted = grant::effective(&record.grant, &record.choice)
            .permissions
            .into_iter()
            .map(|held| held.permission)
            .collect();
        Ok(InstalledGrant {
            signer: self.signer_info(&record.source),
            grant: record.grant,
            granted,
        })
    }

    pub async fn installed_icon(&self, id: &str) -> Result<PluginIcon, PluginError> {
        self.listed(id)?;
        let dir = self.store.dir(id);
        let icon = tokio::task::spawn_blocking(move || Icon::installed(&dir))
            .await
            .map_err(|error| PluginError::io(IoOp::Read, error))?
            .map_err(PackageError::from)?;
        Ok(PluginIcon {
            image: icon.map(|icon| ImageFetchResult {
                mime: icon.mime().to_owned(),
                bytes: STANDARD.encode(icon.bytes()),
            }),
        })
    }

    /// The plugin keeps its link: the scope is read at each call.
    pub async fn set_entries(
        &self,
        id: &str,
        scope: EntryScope,
    ) -> Result<PluginInfo, PluginError> {
        let _changing = self.changing().await;
        let guest = self.listed(id)?;
        guest.entries.set(scope);
        self.save_entries(id, &guest.entries).await?;
        tracing::info!(plugin = id, "entries scope changed");
        let slots = self.slots();
        Ok(info(&slots[find(&slots, id)?]))
    }

    async fn save_optional(&self, id: &str, optional: Vec<String>) -> Result<(), PluginError> {
        let (store, id) = (self.store.clone(), id.to_owned());
        tokio::task::spawn_blocking(move || {
            store.amend(&id, |record| record.choice.optional = optional)
        })
        .await
        .map_err(|error| PluginError::io(IoOp::Write, error))?
    }

    // Read inside the store's lock, so a write that lost the race still saves what the others added.
    async fn save_entries(&self, id: &str, entries: &Entries) -> Result<(), PluginError> {
        let (store, id, entries) = (self.store.clone(), id.to_owned(), entries.clone());
        tokio::task::spawn_blocking(move || {
            store.amend(&id, |record| record.choice.entries = entries.get())
        })
        .await
        .map_err(|error| PluginError::io(IoOp::Write, error))?
    }

    fn listed(&self, id: &str) -> Result<Arc<Guest>, PluginError> {
        let slots = self.slots();
        match &slots[find(&slots, id)?].kind {
            Kind::Guest(guest) => Ok(guest.clone()),
            Kind::Builtin(_) => Err(PluginError::Builtin(id.to_owned())),
        }
    }

    fn guest(&self, plugin: &str) -> Option<Arc<Guest>> {
        self.slots().iter().find_map(|slot| match &slot.kind {
            Kind::Guest(guest) if guest.id == plugin => Some(guest.clone()),
            _ => None,
        })
    }

    pub(crate) fn holds_for(&self, plugin: &str, permissions: &[&str], entry: &str) -> bool {
        self.running(plugin).is_some_and(|(guest, loaded)| {
            permissions.iter().all(|held| loaded.holds(held))
                && guest.entries.refused(&[entry.to_owned()]).is_none()
        })
    }

    /// A plugin the registry does not list reaches no entry.
    pub fn refused_entry(&self, plugin: &str, touched: &[String]) -> Option<String> {
        match self.guest(plugin) {
            Some(guest) => guest.entries.refused(touched).map(str::to_owned),
            None => touched.first().cloned(),
        }
    }

    pub async fn entries_created(&self, plugin: &str, created: &[String]) {
        let Some(guest) = self.guest(plugin) else {
            return;
        };
        guest.entries.add(created);
        if let Err(error) = self.save_entries(plugin, &guest.entries).await {
            tracing::warn!(plugin, %error, "cannot keep the entries the plugin created");
        }
    }
}
