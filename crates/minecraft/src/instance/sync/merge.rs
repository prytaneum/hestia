use std::collections::HashMap;

use chrono::{DateTime, Utc};

use super::entry::{Agreed, Entry, Values};

pub struct Merge<'a> {
    pub agreed: Option<&'a Agreed>,
    pub shared: Vec<Entry>,
    pub local: Values,
    pub edited_at: DateTime<Utc>,
    pub removable: bool,
}

#[derive(Default)]
pub struct Merged {
    pub shared: Vec<Entry>,
    pub local: Values,
    pub agreed: Agreed,
}

impl Merge<'_> {
    pub fn settle(self) -> Merged {
        let mut merged = Merged::default();
        let mut mine: HashMap<String, String> = self.local.iter().cloned().collect();

        for entry in &self.shared {
            let settled = match mine.remove(&entry.key) {
                Some(value) if value != entry.value && self.local_wins(entry, &value) => {
                    Some(Entry {
                        key: entry.key.clone(),
                        value,
                        changed_at: self.edited_at,
                    })
                }
                None if self.removable && self.before(&entry.key) == Some(&entry.value) => None,
                _ => Some(entry.clone()),
            };
            if let Some(entry) = settled {
                merged.share(entry);
            }
        }

        for (key, _) in &self.local {
            let Some(value) = mine.remove(key) else {
                continue;
            };
            if self.belongs_here(key) {
                merged.keep(key.clone(), value);
            } else if self.before(key) != Some(&value) {
                merged.share(Entry {
                    key: key.clone(),
                    value,
                    changed_at: self.edited_at,
                });
            }
        }
        merged
    }

    fn local_wins(&self, shared: &Entry, value: &str) -> bool {
        self.before(&shared.key).is_some_and(|before| {
            *before == shared.value || (before != value && self.edited_at > shared.changed_at)
        })
    }

    fn belongs_here(&self, key: &str) -> bool {
        match self.agreed {
            Some(agreed) => matches!(agreed.get(key), Some(None)),
            None => self.removable,
        }
    }

    fn before(&self, key: &str) -> Option<&String> {
        self.agreed?.get(key)?.as_ref()
    }
}

impl Merged {
    pub fn limit(&mut self, limit: usize) {
        self.shared.drain(..self.shared.len().saturating_sub(limit));
        self.local.drain(..self.local.len().saturating_sub(limit));
        let local = &self.local;
        self.agreed
            .retain(|key, _| local.iter().any(|(kept, _)| kept == key));
    }

    fn share(&mut self, entry: Entry) {
        self.agreed
            .insert(entry.key.clone(), Some(entry.value.clone()));
        self.local.push((entry.key.clone(), entry.value.clone()));
        self.shared.push(entry);
    }

    fn keep(&mut self, key: String, value: String) {
        self.agreed.insert(key.clone(), None);
        self.local.push((key, value));
    }
}
