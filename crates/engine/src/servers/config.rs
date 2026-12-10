//! `server.config`: the JVM settings on the record and the `server.properties`
//! keys, behind one get/set surface.

use anyhow::{bail, Result};
use minecraft::data::properties;
use proto::error::ErrorInfo;
use proto::server::ServerProperty;

use super::{ServerRecord, Servers};
use crate::edition;

impl Servers {
    fn require_java_key(record: &ServerRecord, key: &str) -> Result<()> {
        if record.jvm.get(key).is_some() && record.profile.runtime.java_major().is_none() {
            bail!(ErrorInfo::ConfigKeyNotApplicable {
                key: key.to_string()
            });
        }
        Ok(())
    }

    fn properties_path(&self, record: &ServerRecord) -> std::path::PathBuf {
        self.data_dir(record).join(properties::PROPERTIES)
    }

    /// `Ok(None)` means the key is not set.
    pub fn config_get(&self, id: &str, key: &str) -> Result<Option<String>> {
        let record = self.require(id)?;
        Self::require_java_key(&record, key)?;
        if let Some(value) = record.jvm.get(key) {
            return Ok(value);
        }
        Ok(properties::read_property(
            &self.properties_path(&record),
            key,
        ))
    }

    /// A property key must exist in the **schema** the server generated for its
    /// version, not in the live file, which also carries keys no current version
    /// knows; without a schema any unmanaged key is accepted. An empty value
    /// clears a JVM key. Settings take effect on the next start.
    pub fn config_set(&self, id: &str, key: &str, value: &str) -> Result<()> {
        self.store.mutate(id, |record| {
            Self::require_java_key(record, key)?;
            if record.jvm.set(key, value)? {
                return Ok(());
            }
            if edition::managed_keys(record.edition).contains(&key) {
                bail!(
                    "'{key}' is managed by hestia (the game port is fixed at create with -p; \
                     rcon is configured automatically)"
                );
            }
            let file = self.properties_path(record);
            let schema = self.schema_path(record);
            if schema.is_file() {
                if properties::read_property(&schema, key).is_none() {
                    bail!(ErrorInfo::ConfigKeyUnknown {
                        key: key.to_string()
                    });
                }
            } else {
                tracing::debug!(
                    id = %record.id,
                    key,
                    "no properties schema to validate against; accepting the key"
                );
            }
            edition::check_setting(record.edition, &file, key, value)?;
            properties::merge_properties(&file, &[(key, value.to_string())])
        })
    }

    /// The JVM settings (for a Java server) followed by every current
    /// `server.properties` entry.
    pub fn config_list(&self, id: &str) -> Result<Vec<(String, String)>> {
        let record = self.require(id)?;
        let mut entries = match record.profile.runtime.java_major() {
            Some(_) => record.jvm.entries(),
            None => Vec::new(),
        };
        entries.extend(properties::read_properties(&self.properties_path(&record)));
        Ok(entries)
    }

    /// The schema's keys plus any the live file carries beyond it, each with the
    /// value in effect.
    pub fn properties(&self, id: &str) -> Result<Vec<ServerProperty>> {
        let record = self.require(id)?;
        Ok(properties::describe_properties(
            &properties::read_properties(&self.properties_path(&record)),
            &properties::read_properties(&self.schema_path(&record)),
            edition::managed_keys(record.edition),
        ))
    }
}
