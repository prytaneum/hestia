use std::borrow::Cow;
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ParseError;

pub const TLS_SERVER_NAME: &str = "hestiad";

const DEFAULT_TCP_PORT: u16 = 7420;
const UNIX_SOCKET: &str = "hestiad.sock";
const PIPE_PREFIX: &str = r"\\.\pipe\hestiad-";
const PIPE_FALLBACK_USER: &str = "default";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    Unix(PathBuf),
    Pipe(String),
    Tcp { host: String, port: u16 },
}

impl Endpoint {
    pub fn local(daemon_dir: &Path) -> Self {
        if cfg!(windows) {
            let user = std::env::var("USERNAME")
                .ok()
                .filter(|user| !user.is_empty())
                .unwrap_or_else(|| PIPE_FALLBACK_USER.to_owned());
            Self::Pipe(format!("{PIPE_PREFIX}{}", user.replace('\\', "-")))
        } else {
            Self::Unix(daemon_dir.join(UNIX_SOCKET))
        }
    }
}

impl FromStr for Endpoint {
    type Err = ParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || ParseError::Endpoint(value.to_owned());
        let (scheme, rest) = value.split_once("://").ok_or_else(invalid)?;
        match scheme {
            "unix" if !rest.is_empty() => Ok(Self::Unix(PathBuf::from(rest))),
            "npipe" if !rest.is_empty() => Ok(Self::Pipe(rest.replace('/', "\\"))),
            "tcp" => {
                let (host, port) = host_port(rest).ok_or_else(invalid)?;
                Ok(Self::Tcp {
                    host,
                    port: port.unwrap_or(DEFAULT_TCP_PORT),
                })
            }
            _ => Err(invalid()),
        }
    }
}

fn host_port(value: &str) -> Option<(String, Option<u16>)> {
    let value = value.strip_suffix('/').unwrap_or(value);
    let (host, port) = match value.strip_prefix('[') {
        Some(rest) => {
            let (host, tail) = rest.split_once(']')?;
            match tail {
                "" => (host, None),
                tail => (host, Some(tail.strip_prefix(':')?)),
            }
        }
        None => {
            let (host, port) = value
                .rsplit_once(':')
                .map_or((value, None), |(host, port)| (host, Some(port)));
            if host.contains(':') {
                return None;
            }
            (host, port)
        }
    };
    if host.is_empty() || host.contains(['/', '@']) {
        return None;
    }
    let port = port.map(str::parse).transpose().ok()?;
    Some((host.to_owned(), port))
}

fn bracketed(host: &str) -> Cow<'_, str> {
    if host.contains(':') {
        Cow::Owned(format!("[{host}]"))
    } else {
        Cow::Borrowed(host)
    }
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unix(path) => write!(f, "unix://{}", path.display()),
            Self::Pipe(name) => write!(f, "npipe://{}", name.replace('\\', "/")),
            Self::Tcp { host, port } => write!(f, "tcp://{}:{port}", bracketed(host)),
        }
    }
}

impl Serialize for Endpoint {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Endpoint {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}
