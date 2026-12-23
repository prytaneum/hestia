use common::error::{AppError, ErrorCode, Params};

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ProfileErrorCode {
    Network,
    RateLimited,
    Service,
    InvalidResponse,
}

impl ErrorCode for ProfileErrorCode {
    const DOMAIN: &'static str = "profiles";
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("cannot reach Mojang to look up the player: {0}")]
    Network(#[source] reqwest::Error),
    #[error("Mojang responded with status {0} to a player lookup")]
    Service(u16),
    #[error("invalid player profile from Mojang: {0}")]
    InvalidResponse(String),
}

impl ProfileError {
    pub(super) fn invalid(source: impl std::error::Error) -> Self {
        Self::InvalidResponse(source.to_string())
    }
}

impl AppError for ProfileError {
    type Code = ProfileErrorCode;

    fn code(&self) -> ProfileErrorCode {
        match self {
            Self::Network(_) => ProfileErrorCode::Network,
            Self::Service(429) => ProfileErrorCode::RateLimited,
            Self::Service(_) => ProfileErrorCode::Service,
            Self::InvalidResponse(_) => ProfileErrorCode::InvalidResponse,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::Service(status) => Params::from([("status", status.to_string())]),
            _ => Params::new(),
        }
    }
}
