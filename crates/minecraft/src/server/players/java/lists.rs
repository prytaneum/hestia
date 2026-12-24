use std::path::Path;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::history::MAX_FILE;
use crate::core::fs;
use crate::server::files::ensure_inside;
use crate::server::players::Ban;
use crate::server::{ServerError, properties};

const SEEN: &str = "usercache.json";
const READ_ATTEMPTS: usize = 3;
const READ_RETRY: Duration = Duration::from_millis(50);
const DATE: &str = "%Y-%m-%d %H:%M:%S %z";
const FOREVER: &str = "forever";
const SEEN_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const DEFAULT_REASON: &str = "Banned by an operator.";
const SOURCE: &str = "Server";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum List {
    Seen,
    Operators,
    Whitelist,
    Bans,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Entry {
    pub uuid: Option<Uuid>,
    #[serde(default)]
    pub name: String,
    #[serde(flatten)]
    details: Map<String, Value>,
}

pub(in crate::server) fn list_files() -> impl Iterator<Item = &'static str> {
    [List::Seen, List::Operators, List::Whitelist, List::Bans]
        .into_iter()
        .map(List::file)
}

impl List {
    fn file(self) -> &'static str {
        match self {
            Self::Seen => SEEN,
            Self::Operators => "ops.json",
            Self::Whitelist => "whitelist.json",
            Self::Bans => "banned-players.json",
        }
    }

    pub(super) async fn read(self, root: &Path) -> Result<Vec<Entry>, ServerError> {
        let path = root.join(self.file());
        ensure_inside(root, &path).await?;
        let mut attempt = 1;
        loop {
            let read = fs::read_limited(&path, MAX_FILE).await;
            let Some(bytes) = read.map_err(ServerError::io(&path))? else {
                return Ok(Vec::new());
            };
            match serde_json::from_slice(&bytes) {
                Ok(entries) => return Ok(entries),
                Err(_) if attempt < READ_ATTEMPTS => {
                    attempt += 1;
                    tokio::time::sleep(READ_RETRY).await;
                }
                Err(_) if bytes.trim_ascii().is_empty() => return Ok(Vec::new()),
                Err(error) => {
                    tracing::warn!(path = %path.display(), %error, "invalid player list");
                    return Err(ServerError::InvalidPlayerList(self.file()));
                }
            }
        }
    }

    pub(super) async fn write(self, root: &Path, entries: &[Entry]) -> Result<(), ServerError> {
        let path = root.join(self.file());
        fs::write_json(&path, &entries)
            .await
            .map_err(ServerError::io(&path))
    }
}

impl Entry {
    pub(super) fn plain(uuid: Uuid, name: String) -> Self {
        Self {
            uuid: Some(uuid),
            name,
            details: Map::new(),
        }
    }

    pub(super) fn seen(uuid: Uuid, name: String) -> Self {
        let expires = (Utc::now() + SEEN_FOR).format(DATE).to_string();
        Self {
            details: Map::from_iter([("expiresOn".to_owned(), expires.into())]),
            ..Self::plain(uuid, name)
        }
    }

    pub(super) fn operator(uuid: Uuid, name: String, level: u8) -> Self {
        Self {
            details: Map::from_iter([
                ("level".to_owned(), level.into()),
                ("bypassesPlayerLimit".to_owned(), false.into()),
            ]),
            ..Self::plain(uuid, name)
        }
    }

    pub(super) fn banned(uuid: Uuid, name: String, reason: Option<String>) -> Self {
        let created = Utc::now().format(DATE).to_string();
        let reason = reason.unwrap_or_else(|| DEFAULT_REASON.to_owned());
        Self {
            details: Map::from_iter([
                ("created".to_owned(), created.into()),
                ("source".to_owned(), SOURCE.into()),
                ("expires".to_owned(), FOREVER.into()),
                ("reason".to_owned(), reason.into()),
            ]),
            ..Self::plain(uuid, name)
        }
    }

    pub(super) fn is(&self, uuid: Option<Uuid>, name: &str) -> bool {
        (self.uuid.is_some() && self.uuid == uuid) || self.name.eq_ignore_ascii_case(name)
    }

    pub(super) fn has_expired(&self) -> bool {
        self.expires().is_some_and(|date| date <= Utc::now())
    }

    pub(super) fn ban(&self) -> Option<Ban> {
        if self.has_expired() {
            return None;
        }
        let text = |key| self.text(key);
        let known = |value: &&str| !value.trim().is_empty();
        Some(Ban {
            reason: text("reason")
                .filter(|reason| known(reason) && *reason != DEFAULT_REASON)
                .map(str::to_owned),
            source: text("source").filter(known).map(str::to_owned),
            expires: self.expires(),
        })
    }

    fn expires(&self) -> Option<DateTime<Utc>> {
        let date = DateTime::parse_from_str(self.text("expires")?, DATE).ok()?;
        Some(date.to_utc())
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.details.get(key).and_then(Value::as_str)
    }
}

pub(in crate::server::players) async fn modified(root: &Path) -> Vec<Option<SystemTime>> {
    let lists = [List::Seen, List::Operators, List::Whitelist, List::Bans];
    let files = lists.map(List::file).into_iter().chain([properties::FILE]);
    let mut times = Vec::new();
    for file in files {
        let metadata = tokio::fs::metadata(root.join(file)).await;
        times.push(metadata.ok().and_then(|metadata| metadata.modified().ok()));
    }
    times
}
