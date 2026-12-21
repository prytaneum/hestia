use super::ServerAddress;

const CONNECTING: &str = "Connecting to ";
const LEGACY_LEVEL: &str = "[INFO] ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerJoin {
    pub address: ServerAddress,
}

impl ServerJoin {
    pub fn detect(message: &str) -> Option<Self> {
        let (prefix, target) = message.split_once(CONNECTING)?;
        if !prefix.is_empty() && !prefix.ends_with(LEGACY_LEVEL) {
            return None;
        }
        let (host, port) = target.trim_end().rsplit_once(", ")?;
        Some(Self {
            address: ServerAddress::new(host, port.parse().ok()?),
        })
    }
}
