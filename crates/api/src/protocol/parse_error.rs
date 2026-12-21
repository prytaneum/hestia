#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("invalid endpoint {0:?}: expected unix://, npipe:// or tcp://")]
    Endpoint(String),
    #[error("invalid fingerprint {0:?}")]
    Fingerprint(String),
    #[error("invalid join token")]
    JoinToken,
}
