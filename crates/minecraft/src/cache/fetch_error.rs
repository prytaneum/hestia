#[derive(Debug, thiserror::Error)]
pub(crate) enum FetchError {
    #[error(transparent)]
    Network(reqwest::Error),
    #[error("status {status}: {body}")]
    Service { status: u16, body: String },
    #[error(transparent)]
    InvalidResponse(serde_json::Error),
}
