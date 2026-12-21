use std::net::IpAddr;

use super::MultiplayerError;

const DEFAULT_PORT: u16 = 25565;
const MAX_HOST: usize = 255;
const FORBIDDEN: &[char] = &['$', '{', '}', '/', '\\', '"', '\'', '<', '>', '@', '?', '#'];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ServerAddress {
    pub host: String,
    pub port: u16,
}

impl ServerAddress {
    pub fn parse(address: &str) -> Result<Self, MultiplayerError> {
        split(address.trim())
            .filter(|(host, _)| is_host(host))
            .map(|(host, port)| Self::new(host, port))
            .ok_or_else(|| MultiplayerError::InvalidAddress(address.to_owned()))
    }

    pub(super) fn new(host: &str, port: u16) -> Self {
        Self {
            host: host.trim_end_matches('.').to_lowercase(),
            port,
        }
    }

    pub(super) fn may_redirect(&self) -> bool {
        self.port == DEFAULT_PORT && self.host.parse::<IpAddr>().is_err()
    }
}

fn split(address: &str) -> Option<(&str, u16)> {
    if let Some(bracketed) = address.strip_prefix('[') {
        let (host, rest) = bracketed.split_once(']')?;
        return match rest {
            "" => Some((host, DEFAULT_PORT)),
            _ => Some((host, port(rest.strip_prefix(':')?)?)),
        };
    }
    match address.split_once(':') {
        Some((host, rest)) if !rest.contains(':') => Some((host, port(rest)?)),
        _ => Some((address, DEFAULT_PORT)),
    }
}

fn port(text: &str) -> Option<u16> {
    if text.is_empty() {
        return Some(DEFAULT_PORT);
    }
    text.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| text.parse().ok())?
}

fn is_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= MAX_HOST
        && !host.starts_with('-')
        && !host
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || FORBIDDEN.contains(&c))
}
