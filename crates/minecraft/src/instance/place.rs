use crate::multiplayer::ServerJoin;

const LEGACY_LEVEL: &str = "[INFO] ";
const SINGLEPLAYER: &str = "Starting integrated minecraft server version ";
const LEFT: [&str; 3] = [
    "Stopping singleplayer server as player logged out",
    "Client disconnected with reason: ",
    "Couldn't connect to server",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Menu,
    Singleplayer,
    Multiplayer,
}

impl Place {
    pub fn detect(message: &str) -> Option<Self> {
        if ServerJoin::detect(message).is_some() {
            return Some(Self::Multiplayer);
        }
        let message = message
            .split_once(LEGACY_LEVEL)
            .map_or(message, |(_, message)| message);
        if message.starts_with(SINGLEPLAYER) {
            Some(Self::Singleplayer)
        } else if LEFT.iter().any(|left| message.starts_with(left)) {
            Some(Self::Menu)
        } else {
            None
        }
    }
}
