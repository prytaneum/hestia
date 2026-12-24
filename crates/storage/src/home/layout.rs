use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{HomeLock, HomeMarker, LAYOUT_VERSION, Meta};
use crate::StorageError;

const MARKER: &str = "home.json";
const DB: &str = "hestia.db";
const LOCK: &str = ".lock";
const DAEMON_LOCK: &str = ".daemon.lock";
const INSTANCES: &str = "instances";
const SERVERS: &str = "servers";
const BACKUPS: &str = "backups";
const DAEMON: &str = "daemon";
const KEYS: &str = "keys";
const SKINS: &str = "skins";
const JAVA: &str = "java";
const META: &str = "meta";
const CACHE: &str = "cache";
const TMP: &str = "tmp";
const LOGS: &str = "logs";

const OWNED: &[&str] = &[
    MARKER,
    DB,
    "hestia.db-wal",
    "hestia.db-shm",
    "hestia.db-journal",
    INSTANCES,
    SERVERS,
    BACKUPS,
    DAEMON,
    KEYS,
    SKINS,
    JAVA,
    META,
    CACHE,
    TMP,
    LOGS,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    root: PathBuf,
}

impl Layout {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn is_home(path: &Path) -> bool {
        path.join(MARKER).is_file()
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn marker(&self) -> PathBuf {
        self.root.join(MARKER)
    }

    pub fn db(&self) -> PathBuf {
        self.root.join(DB)
    }

    pub fn lock_file(&self) -> PathBuf {
        self.root.join(LOCK)
    }

    pub fn daemon_lock_file(&self) -> PathBuf {
        self.root.join(DAEMON_LOCK)
    }

    pub fn instances(&self) -> PathBuf {
        self.root.join(INSTANCES)
    }

    pub fn instance(&self, id: &str) -> PathBuf {
        self.instances().join(id)
    }

    pub fn servers(&self) -> PathBuf {
        self.root.join(SERVERS)
    }

    pub fn server(&self, id: &str) -> PathBuf {
        self.servers().join(id)
    }

    pub fn backups(&self) -> PathBuf {
        self.root.join(BACKUPS)
    }

    pub fn daemon_config_file(&self) -> PathBuf {
        self.daemon().join("daemon.json")
    }

    pub fn daemon(&self) -> PathBuf {
        self.root.join(DAEMON)
    }

    pub fn keys(&self) -> PathBuf {
        self.root.join(KEYS)
    }

    pub fn skins(&self) -> PathBuf {
        self.root.join(SKINS)
    }

    pub fn java(&self) -> PathBuf {
        self.root.join(JAVA)
    }

    pub fn meta(&self) -> Meta {
        Meta::new(self.root.join(META))
    }

    pub fn cache(&self) -> PathBuf {
        self.root.join(CACHE)
    }

    pub fn tmp(&self) -> PathBuf {
        self.root.join(TMP)
    }

    pub fn logs(&self) -> PathBuf {
        self.root.join(LOGS)
    }

    pub(crate) fn owned(&self) -> impl Iterator<Item = PathBuf> + '_ {
        OWNED.iter().map(|name| self.root.join(name))
    }

    pub fn open(&self) -> Result<HomeLock, StorageError> {
        let lock = HomeLock::acquire(self)?;
        self.check_marker()?;

        let tmp = self.tmp();
        match fs::remove_dir_all(&tmp) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(StorageError::io(&tmp)(error)),
        }

        Ok(lock)
    }

    pub fn open_daemon(&self) -> Result<HomeLock, StorageError> {
        let lock = HomeLock::acquire_daemon(self)?;
        self.check_marker()?;
        Ok(lock)
    }

    fn check_marker(&self) -> Result<(), StorageError> {
        match HomeMarker::read(&self.marker())? {
            Some(marker) if marker.layout > LAYOUT_VERSION => {
                Err(StorageError::UnsupportedLayout {
                    path: self.root.clone(),
                    found: marker.layout,
                    supported: LAYOUT_VERSION,
                })
            }
            Some(_) => Ok(()),
            None => HomeMarker::current().write(&self.marker()),
        }
    }
}
