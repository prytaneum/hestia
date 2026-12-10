//! Schema versioning for the documents hestia owns on disk.
//!
//! Every user-owned document — the settings, the accounts, an entry's record,
//! its content index, the skin library — carries the version of the schema it
//! was written with, in a top-level
//! [`FIELD`]. A build that opens one therefore knows, before it decodes
//! anything, whether it is looking at a shape it understands or a shape from a
//! build newer than itself.
//!
//! The stamp is **per document, not per data home**. A `server.json` restored
//! from a backup, an entry directory copied between machines, and the record
//! travelling inside an exported archive are all the same problem, and only a
//! self-describing document answers it — a single version file at the root
//! would speak for files it never saw written.
//!
//! # What is deliberately not versioned
//!
//! Derived state — process records,
//! installed-runtime records, the download cache. A document nothing is lost by
//! discarding does not need a migration path; it needs deleting and
//! regenerating, which is what already happens when one fails to read. Desktop
//! preferences are excluded too: they are schema-less by design and the
//! front-end owns their keys.

pub mod notices;

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

/// The stamped field, on the document's top-level object.
pub const FIELD: &str = "schemaVersion";

/// The version an unstamped document is read as.
const BASELINE: u32 = 1;

/// The suffix a document that could not be read is renamed with.
const ASIDE: &str = "unreadable";

/// A document hestia persists and must be able to read back across versions.
///
/// Implementors serialize to a JSON **object** — that is where the stamp goes —
/// and tolerate unknown fields, which serde's derive does by default.
pub trait Document: Serialize + DeserializeOwned {
    /// What this document is called, for logs, warnings and the name of a
    /// quarantined copy. Its file name where it has a fixed one.
    const NAME: &'static str;

    /// The schema this build writes.
    const VERSION: u32 = BASELINE;
}

#[derive(Debug, thiserror::Error)]
pub enum SchemaError {
    #[error(
        "{document} was written by a newer hestia (schema {found}; this build reads up to \
         {supported})"
    )]
    FromTheFuture {
        document: &'static str,
        found: u32,
        supported: u32,
    },
    #[error("{document} declares a schema version that is not a whole number 1 or above")]
    BadVersion { document: &'static str },
    #[error("{document} is not valid JSON: {source}")]
    Malformed {
        document: &'static str,
        source: serde_json::Error,
    },
    #[error("{document} does not match schema {version}: {source}")]
    Invalid {
        document: &'static str,
        version: u32,
        source: serde_json::Error,
    },
    #[error("{document} does not serialize to a JSON object, so it cannot be stamped")]
    NotAnObject { document: &'static str },
    #[error("cannot read {document} at {path}: {source}")]
    Read {
        document: &'static str,
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{document} at {path} is unusable and cannot be set aside: {source}")]
    Aside {
        document: &'static str,
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot write {document} at {path}: {source}")]
    Write {
        document: &'static str,
        path: PathBuf,
        source: std::io::Error,
    },
}

/// Decode a stored JSON value, refusing one from a newer build. Pure: no file is
/// read, written or set aside, so a caller that owns a document from somewhere
/// other than the data home — an archive — applies its own policy to the
/// failure.
pub fn decode<T: Document>(mut value: Value) -> Result<T, SchemaError> {
    let stored = stamp::<T>(&value)?;
    if stored > T::VERSION {
        return Err(SchemaError::FromTheFuture {
            document: T::NAME,
            found: stored,
            supported: T::VERSION,
        });
    }

    if let Some(object) = value.as_object_mut() {
        object.remove(FIELD);
    }

    serde_json::from_value(value).map_err(|source| SchemaError::Invalid {
        document: T::NAME,
        version: T::VERSION,
        source,
    })
}

/// Serialize a document and stamp it with the schema this build writes.
pub fn encode<T: Document>(document: &T) -> Result<Value, SchemaError> {
    let mut value = serde_json::to_value(document).map_err(|source| SchemaError::Invalid {
        document: T::NAME,
        version: T::VERSION,
        source,
    })?;
    let Some(object) = value.as_object_mut() else {
        return Err(SchemaError::NotAnObject { document: T::NAME });
    };
    object.insert(FIELD.to_string(), Value::from(T::VERSION));
    Ok(value)
}

/// Read a document, or `None` when there is none to read.
///
/// A file that cannot be read *as this document* — malformed or from a newer
/// build — is renamed aside rather than treated as absent, because the caller's
/// next write would otherwise land on top of it. The quarantine is recorded as a
/// [`notices`] warning so somebody other than the log finds out.
///
/// A file that cannot be read at all is logged and also answers `None`; a
/// caller whose next step is to write the document back uses [`try_load`], so
/// that it never overwrites what it could not read.
pub fn load<T: Document>(path: &Path) -> Option<T> {
    try_load(path).unwrap_or_else(|error| {
        tracing::warn!(path = %path.display(), %error, "document not loaded");
        None
    })
}

/// [`load`], except that only a missing file is `Ok(None)`. A file that cannot
/// be read, or is unusable and cannot be set aside, is an error: the caller
/// must not treat it as empty and write over it.
pub fn try_load<T: Document>(path: &Path) -> Result<Option<T>, SchemaError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(SchemaError::Read {
                document: T::NAME,
                path: path.to_path_buf(),
                source,
            })
        }
    };

    let value = match serde_json::from_str::<Value>(&text) {
        Ok(value) => value,
        Err(source) => {
            return set_aside::<T>(
                path,
                SchemaError::Malformed {
                    document: T::NAME,
                    source,
                },
            )
            .map(|()| None)
        }
    };

    match decode::<T>(value) {
        Ok(document) => Ok(Some(document)),
        Err(error) => set_aside::<T>(path, error).map(|()| None),
    }
}

/// Write a document, stamped, through a temp file renamed into place — so a
/// failure or a crash leaves the previous version intact rather than a
/// half-written one.
pub fn save<T: Document>(path: &Path, document: &T) -> Result<(), SchemaError> {
    write(path, document, crate::fs::atomic::write)
}

/// [`save`], owner-only where permissions exist. For anything holding a token.
pub fn save_private<T: Document>(path: &Path, document: &T) -> Result<(), SchemaError> {
    write(path, document, crate::fs::atomic::write_private)
}

fn write<T: Document>(
    path: &Path,
    document: &T,
    commit: fn(&Path, &[u8]) -> std::io::Result<()>,
) -> Result<(), SchemaError> {
    let failed = |source| SchemaError::Write {
        document: T::NAME,
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    let value = encode(document)?;
    let text = serde_json::to_string_pretty(&value).map_err(|source| SchemaError::Invalid {
        document: T::NAME,
        version: T::VERSION,
        source,
    })?;
    commit(path, format!("{text}\n").as_bytes()).map_err(failed)
}

fn stamp<T: Document>(value: &Value) -> Result<u32, SchemaError> {
    match value.get(FIELD) {
        None => Ok(BASELINE),
        Some(Value::Number(number)) => number
            .as_u64()
            .filter(|found| (u64::from(BASELINE)..=u64::from(u32::MAX)).contains(found))
            .map(|found| found as u32)
            .ok_or(SchemaError::BadVersion { document: T::NAME }),
        Some(_) => Err(SchemaError::BadVersion { document: T::NAME }),
    }
}

/// Move an unreadable document out of the way and record why.
///
/// A rename that itself fails leaves the file where it is, so it is an error:
/// the caller must not go on to write over it.
fn set_aside<T: Document>(path: &Path, error: SchemaError) -> Result<(), SchemaError> {
    let destination = aside_path(path);
    match crate::fs::rename(path, &destination) {
        Ok(()) => {
            tracing::warn!(
                path = %path.display(),
                kept = %destination.display(),
                "{error}; it was set aside and this build is starting from defaults"
            );
            notices::record(notices::Quarantine {
                document: T::NAME.to_string(),
                path: destination.display().to_string(),
                detail: error.to_string(),
            });
            Ok(())
        }
        Err(source) => {
            tracing::error!(
                path = %path.display(),
                "{error}; it could not be set aside either ({source})"
            );
            notices::record(notices::Quarantine {
                document: T::NAME.to_string(),
                path: path.display().to_string(),
                detail: error.to_string(),
            });
            Err(SchemaError::Aside {
                document: T::NAME,
                path: path.to_path_buf(),
                source,
            })
        }
    }
}

fn aside_named(path: &Path, tag: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{tag}"));
    path.with_file_name(name)
}

/// `<file>.unreadable-<stamp>`, disambiguated if one already exists — two
/// quarantines of the same file within a second must not overwrite each other,
/// which would defeat the point of keeping them.
fn aside_path(path: &Path) -> PathBuf {
    let stamp = crate::utc_stamp(crate::now_unix());
    let first = aside_named(path, &format!("{ASIDE}-{stamp}"));
    if !first.exists() {
        return first;
    }
    for attempt in 1..u32::MAX {
        let next = aside_named(path, &format!("{ASIDE}-{stamp}-{attempt}"));
        if !next.exists() {
            return next;
        }
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
    #[serde(default, rename_all = "camelCase")]
    struct Doc {
        name: String,
        count: u32,
    }

    impl Document for Doc {
        const NAME: &'static str = "doc.json";
    }

    fn temp() -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix("hestia-schema-")
            .tempdir()
            .expect("temp dir")
    }

    #[test]
    fn a_saved_document_is_stamped_and_reads_back() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        let doc = Doc {
            name: "one".to_string(),
            count: 2,
        };

        save(&path, &doc).unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        let raw: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(raw[FIELD], Value::from(1));
        assert_eq!(load::<Doc>(&path), Some(doc));
    }

    #[test]
    fn a_missing_document_is_absent_not_quarantined() {
        let dir = temp();
        assert!(load::<Doc>(&dir.path().join("nothing.json")).is_none());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error_not_an_empty_document() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::create_dir(&path).unwrap();

        assert!(matches!(
            try_load::<Doc>(&path),
            Err(SchemaError::Read { .. })
        ));
        assert!(load::<Doc>(&path).is_none());
        assert!(path.is_dir(), "it is left exactly where it was");
    }

    #[test]
    fn an_unstamped_document_is_read_as_the_baseline() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::write(&path, r#"{"name":"plain"}"#).unwrap();

        assert_eq!(load::<Doc>(&path).expect("loads").name, "plain");
    }

    #[test]
    fn a_document_from_the_future_is_set_aside_never_decoded() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::write(&path, r#"{"schemaVersion":9,"name":"tomorrow"}"#).unwrap();

        assert!(load::<Doc>(&path).is_none());

        assert!(!path.exists(), "the original is not left to be overwritten");
        let kept = quarantined(dir.path());
        assert!(kept.contains("tomorrow"), "the content survived in {kept}");
    }

    #[test]
    fn malformed_json_is_set_aside() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::write(&path, "{ not json").unwrap();

        assert!(load::<Doc>(&path).is_none());
        assert!(quarantined(dir.path()).contains("not json"));
    }

    #[test]
    fn a_document_that_does_not_match_its_declared_schema_is_set_aside() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::write(&path, r#"{"schemaVersion":1,"count":"not a number"}"#).unwrap();

        assert!(load::<Doc>(&path).is_none());
        assert!(quarantined(dir.path()).contains("not a number"));
    }

    #[test]
    fn a_non_numeric_stamp_is_set_aside_rather_than_assumed() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::write(&path, r#"{"schemaVersion":"1","name":"odd"}"#).unwrap();

        assert!(load::<Doc>(&path).is_none());
        assert!(quarantined(dir.path()).contains("odd"));
    }

    #[test]
    fn a_quarantine_is_recorded_where_a_front_end_can_see_it() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        let mark = notices::mark();
        std::fs::write(&path, "{ broken").unwrap();

        load::<Doc>(&path);

        let mine: Vec<_> = notices::since(mark)
            .into_iter()
            .filter(|q| q.path.starts_with(&dir.path().display().to_string()))
            .collect();
        assert_eq!(mine.len(), 1, "got {mine:?}");
    }

    #[test]
    fn two_quarantines_of_one_file_do_not_overwrite_each_other() {
        let dir = temp();
        let path = dir.path().join("doc.json");
        std::fs::write(&path, "{ first").unwrap();
        load::<Doc>(&path);
        std::fs::write(&path, "{ second").unwrap();
        load::<Doc>(&path);

        let kept: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(ASIDE))
            .collect();
        assert_eq!(kept.len(), 2);
    }

    fn quarantined(dir: &Path) -> String {
        let entry = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_string_lossy().contains(ASIDE))
            .expect("a quarantined copy");
        std::fs::read_to_string(entry.path()).unwrap()
    }
}
