//! How the interchange formats name a flavor's loader. A Modrinth pack keys its
//! `dependencies` by a loader key, a Prism instance lists a loader as a
//! component uid, and a plugin's pack format names it its own way; each
//! registered flavor declares the key per format id, so the formats read the
//! registry instead of keeping a table that a new flavor would have to edit.

#[derive(Debug, Clone)]
struct Entry {
    flavor: String,
    keys: Vec<(String, String)>,
}

impl Entry {
    fn key(&self, format: &str) -> Option<&str> {
        self.keys
            .iter()
            .find(|(id, _)| id == format)
            .map(|(_, key)| key.as_str())
    }
}

/// The interchange keys of the flavors registered when it was taken.
#[derive(Debug, Clone, Default)]
pub struct Loaders(Vec<Entry>);

impl Loaders {
    /// Each flavor's id with its `(format id, key)` claims. A key one flavor
    /// already claimed stays with it, so the caller lists the launcher's own
    /// flavors first: a plugin's flavor then cannot take over the loader of one
    /// it did not replace.
    pub fn of<'a, K>(flavors: impl IntoIterator<Item = (&'a str, K)>) -> Self
    where
        K: IntoIterator<Item = (&'a str, &'a str)>,
    {
        let mut claimed: Vec<(String, String)> = Vec::new();
        let mut entries = Vec::new();
        for (flavor, claims) in flavors {
            let keys: Vec<(String, String)> = claims
                .into_iter()
                .map(|(format, key)| (format.to_string(), key.to_string()))
                .filter(|claim| !claimed.contains(claim))
                .collect();
            claimed.extend(keys.iter().cloned());
            if !keys.is_empty() {
                entries.push(Entry {
                    flavor: flavor.to_string(),
                    keys,
                });
            }
        }
        Loaders(entries)
    }

    /// The key the format `format` names `flavor`'s loader by.
    pub fn key_of(&self, format: &str, flavor: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|entry| entry.flavor == flavor)
            .and_then(|entry| entry.key(format))
    }

    /// The flavor the format `format` means by the loader `key`.
    pub fn flavor_of(&self, format: &str, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|entry| entry.key(format) == Some(key))
            .map(|entry| entry.flavor.as_str())
    }
}
