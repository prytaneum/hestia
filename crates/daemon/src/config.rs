use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use api::protocol::Endpoint;
use clap::{Parser, Subcommand};
use serde::Deserialize;
use storage::Layout;

use crate::DaemonError;

pub const SHIM: &str = "shim";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub hosts: Vec<Endpoint>,
    pub backups: Option<PathBuf>,
}

impl Config {
    pub fn load(home: &Layout, fallback_dir: &Path) -> Result<Self, DaemonError> {
        let path = home.daemon_config_file();
        let mut config: Self = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|source| DaemonError::File {
                path: path.clone(),
                source,
            })?,
            Err(error) if error.kind() == ErrorKind::NotFound => Self::default(),
            Err(error) => return Err(DaemonError::io(path.display())(error)),
        };
        if config.hosts.is_empty() {
            config
                .hosts
                .push(Endpoint::local(&home.daemon(), fallback_dir));
        }
        Ok(config)
    }
}

#[derive(Debug, Parser)]
#[command(name = "hestiad", version, about = "Hestia daemon")]
pub struct Args {
    #[arg(short = 'H', long = "host", value_name = "ENDPOINT")]
    pub hosts: Vec<Endpoint>,
    #[arg(long, help = "Let the daemon's group connect to its unix sockets")]
    pub group_socket: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(name = SHIM, hide = true)]
    Shim,
}
