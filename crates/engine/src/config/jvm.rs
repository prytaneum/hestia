//! Per-entry JVM tuning: the memory and extra-flag settings, set under their
//! keys (memory is checked against the host's installed amount) and merged with
//! the launcher-wide defaults.

use anyhow::Result;
use minecraft::launch::jvm::{self, parse_jvm_args};
use proto::entry::{KeyKind, KeyRule};
use proto::error::Reason;
use serde::{Deserialize, Serialize};

use super::keys::{self, invalid};

/// The reserved per-entry JVM setting keys, shared by the server and instance
/// `config` surfaces.
pub const MEMORY_KEY: &str = "memory";
pub const JVM_ARGS_KEY: &str = "jvm-args";

/// Per-entry JVM tuning stored on a server/instance record: a single memory
/// value driving both `-Xms`/`-Xmx`, plus extra flags injected at launch.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[serde(default, rename_all = "camelCase")]
pub struct JavaSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub jvm_args: Vec<String>,
}

impl JavaSettings {
    pub(crate) fn rules() -> Vec<KeyRule> {
        vec![
            keys::rule(MEMORY_KEY, KeyKind::Memory),
            keys::rule(JVM_ARGS_KEY, KeyKind::JvmArgs),
        ]
    }

    /// The current value of a JVM key, or `None` (outer) when `key` is not one
    /// of the reserved JVM keys — the signal to fall through to properties. The
    /// inner `None` means the key is a JVM key but unset.
    pub fn get(&self, key: &str) -> Option<Option<String>> {
        match key {
            MEMORY_KEY => Some(self.memory.clone()),
            JVM_ARGS_KEY => Some(if self.jvm_args.is_empty() {
                None
            } else {
                Some(self.jvm_args.join(" "))
            }),
            _ => None,
        }
    }

    /// Apply a JVM key. `Ok(false)` means `key` is not a JVM key (fall through
    /// to properties); an empty value clears the setting; an invalid value is
    /// `Err`.
    pub fn set(&mut self, key: &str, value: &str) -> Result<bool> {
        match key {
            MEMORY_KEY => {
                self.memory = if value.trim().is_empty() {
                    None
                } else {
                    Some(normalize_memory(value).map_err(invalid(key))?)
                };
                Ok(true)
            }
            JVM_ARGS_KEY => {
                self.jvm_args = parse_jvm_args(value).map_err(invalid(key))?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Both reserved keys with their current values (empty when unset), so a
    /// `config list` always shows what is settable.
    pub fn entries(&self) -> Vec<(String, String)> {
        vec![
            (
                MEMORY_KEY.to_string(),
                self.memory.clone().unwrap_or_default(),
            ),
            (JVM_ARGS_KEY.to_string(), self.jvm_args.join(" ")),
        ]
    }

    /// These settings with unset fields filled from `defaults` — how the
    /// launcher-wide `defaults.*` config keys reach an entry that never set
    /// its own.
    pub fn or_defaults(&self, defaults: &JavaSettings) -> JavaSettings {
        JavaSettings {
            memory: self.memory.clone().or_else(|| defaults.memory.clone()),
            jvm_args: if self.jvm_args.is_empty() {
                defaults.jvm_args.clone()
            } else {
                self.jvm_args.clone()
            },
        }
    }

    /// The JVM flags these settings inject: the memory pair first, then the
    /// extra args.
    pub fn flags(&self) -> Vec<String> {
        let mut flags = Vec::new();
        if let Some(memory) = &self.memory {
            flags.push(format!("-Xms{memory}"));
            flags.push(format!("-Xmx{memory}"));
        }
        flags.extend(self.jvm_args.iter().cloned());
        flags
    }
}

/// [`jvm::normalize_memory`] held to this machine's installed memory.
pub(crate) fn normalize_memory(value: &str) -> Result<String, Reason> {
    jvm::normalize_memory(value, crate::machine::total_memory())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_memory_setting_is_normalized_and_cleared() {
        let mut s = JavaSettings::default();
        assert!(s.set(MEMORY_KEY, "4g").unwrap());
        assert_eq!(s.memory.as_deref(), Some("4G"));
        assert_eq!(s.flags(), ["-Xms4G", "-Xmx4G"]);
        assert!(s.set(MEMORY_KEY, "2048M").unwrap());
        assert_eq!(s.memory.as_deref(), Some("2G"));
        assert!(s.set(MEMORY_KEY, "6656M").unwrap());
        assert_eq!(s.memory.as_deref(), Some("6656M"));
        assert!(s.set(MEMORY_KEY, "1048576k").unwrap());
        assert_eq!(s.memory.as_deref(), Some("1G"));
        assert!(s.set(MEMORY_KEY, "").unwrap());
        assert_eq!(s.memory, None);
        for bad in ["4", "G", "0G", "4GB", "4.5G", "-4G", "four"] {
            assert!(s.set(MEMORY_KEY, bad).is_err(), "'{bad}' must be rejected");
        }
    }
}
