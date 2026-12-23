use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use api::protocol::Endpoint;
use common::fs::write_private;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use storage::{Layout, Platform, Roots};

use super::{Context, DEFAULT_CONTEXT};
use crate::ClientError;

const CONTEXTS_DIR: &str = "contexts";
const CURRENT_FILE: &str = "context.json";
const LOCAL_DAEMON_FILE: &str = "local-daemon.json";
const EXTENSION: &str = "json";

#[derive(Debug, Clone)]
pub struct ContextStore {
    roots: Roots,
    system: Option<Endpoint>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Current {
    #[serde(default)]
    context: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct LocalDaemonSettings {
    #[serde(default)]
    binary: Option<PathBuf>,
}

impl ContextStore {
    pub fn new(roots: &Roots) -> Self {
        Self {
            roots: roots.clone(),
            system: Endpoint::system(),
        }
    }

    pub fn user() -> Result<Self, ClientError> {
        Ok(Self::new(&Roots::new(&Platform::current()?)))
    }

    pub(crate) fn without_system(&self) -> Self {
        Self {
            roots: self.roots.clone(),
            system: None,
        }
    }

    pub fn local(&self) -> Result<Context, ClientError> {
        Ok(Context::adhoc(
            DEFAULT_CONTEXT.to_owned(),
            self.local_endpoint()?,
        ))
    }

    pub fn daemon_config_file(&self) -> Result<PathBuf, ClientError> {
        Ok(self.home()?.daemon_config_file())
    }

    pub(crate) fn home(&self) -> Result<Layout, ClientError> {
        Ok(Layout::new(storage::current(&self.roots)?.home))
    }

    pub(crate) fn daemon_binary(&self) -> Result<Option<PathBuf>, ClientError> {
        let settings: LocalDaemonSettings =
            read_json(&self.root().join(LOCAL_DAEMON_FILE))?.unwrap_or_default();
        Ok(settings.binary)
    }

    pub(crate) fn set_daemon_binary(&self, binary: Option<PathBuf>) -> Result<(), ClientError> {
        write_json(
            &self.root().join(LOCAL_DAEMON_FILE),
            &LocalDaemonSettings { binary },
        )
    }

    fn local_endpoint(&self) -> Result<Endpoint, ClientError> {
        let home = self.home()?;
        let local = Endpoint::local(&home.daemon(), &self.roots.daemon());
        Ok(match &self.system {
            Some(system) if !socket_exists(&local) && socket_exists(system) => system.clone(),
            _ => local,
        })
    }

    pub fn current(&self) -> Result<String, ClientError> {
        let current: Current = read_json(&self.root().join(CURRENT_FILE))?.unwrap_or_default();
        Ok(current
            .context
            .unwrap_or_else(|| DEFAULT_CONTEXT.to_owned()))
    }

    pub fn set_current(&self, name: &str) -> Result<(), ClientError> {
        let current = Current {
            context: (name != DEFAULT_CONTEXT).then(|| name.to_owned()),
        };
        write_json(&self.root().join(CURRENT_FILE), &current)
    }

    pub fn get(&self, name: &str) -> Result<Context, ClientError> {
        if name == DEFAULT_CONTEXT {
            return self.local();
        }
        validate(name)?;
        let mut context: Context = read_json(&self.path(name))?
            .ok_or_else(|| ClientError::UnknownContext(name.to_owned()))?;
        context.name = name.to_owned();
        Ok(context)
    }

    pub fn contains(&self, name: &str) -> Result<bool, ClientError> {
        if name == DEFAULT_CONTEXT {
            return Ok(true);
        }
        validate(name)?;
        Ok(self.path(name).is_file())
    }

    pub fn list(&self) -> Result<Vec<Context>, ClientError> {
        self.names()?.iter().map(|name| self.get(name)).collect()
    }

    pub fn names(&self) -> Result<Vec<String>, ClientError> {
        let dir = self.root().join(CONTEXTS_DIR);
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(vec![DEFAULT_CONTEXT.to_owned()]);
            }
            Err(error) => return Err(ClientError::io(dir.display())(error)),
        };
        let mut names = Vec::new();
        for entry in entries {
            let path = entry.map_err(ClientError::io(dir.display()))?.path();
            if path
                .extension()
                .is_some_and(|extension| extension == EXTENSION)
                && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
                && validate(name).is_ok()
            {
                names.push(name.to_owned());
            }
        }
        names.sort();
        names.insert(0, DEFAULT_CONTEXT.to_owned());
        Ok(names)
    }

    pub fn add(&self, context: &Context) -> Result<(), ClientError> {
        if self.contains(&context.name)? {
            return Err(ClientError::ContextExists(context.name.clone()));
        }
        write_json(&self.path(&context.name), context)
    }

    pub fn remove(&self, name: &str) -> Result<(), ClientError> {
        validate(name)?;
        let path = self.path(name);
        std::fs::remove_file(&path).map_err(|error| match error.kind() {
            ErrorKind::NotFound => ClientError::UnknownContext(name.to_owned()),
            _ => ClientError::io(path.display())(error),
        })?;
        if self.current()? == name {
            self.set_current(DEFAULT_CONTEXT)?;
        }
        Ok(())
    }

    fn root(&self) -> &Path {
        self.roots.anchor()
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root()
            .join(CONTEXTS_DIR)
            .join(name)
            .with_extension(EXTENSION)
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, ClientError> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|source| ClientError::File {
                path: path.to_owned(),
                source,
            }),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ClientError::io(path.display())(error)),
    }
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), ClientError> {
    let bytes = serde_json::to_vec_pretty(value)?;
    write_private(path, &bytes).map_err(ClientError::io(path.display()))
}

const MAX_LEN: usize = 64;
const DEVICES: &[&str] = &["CON", "PRN", "AUX", "NUL"];
const NUMBERED_DEVICES: &[&str] = &["COM", "LPT"];

pub fn validate(name: &str) -> Result<(), ClientError> {
    if name == DEFAULT_CONTEXT {
        return Err(ClientError::DefaultContext);
    }
    let allowed = name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if name.is_empty() || name.len() > MAX_LEN || !allowed || is_device(name) {
        return Err(ClientError::InvalidContextName(name.to_owned()));
    }
    Ok(())
}

fn is_device(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    if DEVICES.contains(&upper.as_str()) {
        return true;
    }
    match upper.split_at_checked(3) {
        Some((prefix, digit)) => {
            NUMBERED_DEVICES.contains(&prefix)
                && digit.len() == 1
                && digit.bytes().all(|byte| matches!(byte, b'1'..=b'9'))
        }
        None => false,
    }
}

fn socket_exists(endpoint: &Endpoint) -> bool {
    matches!(endpoint, Endpoint::Unix(path) if path.exists())
}
