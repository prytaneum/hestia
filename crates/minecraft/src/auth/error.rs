use common::error::{AppError, ErrorCode, Params};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::IntoStaticStr, strum::Display)]
#[strum(serialize_all = "snake_case")]
pub enum Step {
    DeviceToken,
    SisuAuthenticate,
    OAuthToken,
    OAuthRefresh,
    SisuAuthorize,
    XstsAuthorize,
    MinecraftToken,
    Entitlements,
    Profile,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("sign-in was cancelled")]
    Cancelled,
    #[error("sign-in timed out")]
    TimedOut,
    #[error("the Microsoft account has no Xbox profile")]
    NoXboxAccount,
    #[error("the account belongs to a child and must be added to a family")]
    ChildAccount,
    #[error("Xbox Live is not available in this region")]
    RegionUnavailable,
    #[error("the account requires age verification")]
    AgeVerification,
    #[error("the account is banned from Xbox Live")]
    Banned,
    #[error("the Xbox terms of use have not been accepted")]
    TermsNotAccepted,
    #[error("the account does not own Minecraft")]
    NotOwned,
    #[error("the sign-in session expired")]
    SessionExpired,
    #[error("account {0} not found")]
    AccountNotFound(Uuid),
    #[error("network error during {step}: {source}")]
    Network {
        step: Step,
        #[source]
        source: reqwest::Error,
    },
    #[error("{step} failed with status {status}: {body}")]
    Service {
        step: Step,
        status: u16,
        body: String,
    },
    #[error("internal error: {0}")]
    Internal(String),
    #[error(transparent)]
    Db(#[from] db::DbError),
}

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum AuthErrorCode {
    Cancelled,
    TimedOut,
    NoXboxAccount,
    ChildAccount,
    RegionUnavailable,
    AgeVerification,
    Banned,
    TermsNotAccepted,
    NotOwned,
    SessionExpired,
    AccountNotFound,
    Network,
    Service,
    Internal,
}

impl ErrorCode for AuthErrorCode {
    const DOMAIN: &'static str = "auth";
}

impl AppError for AuthError {
    type Code = AuthErrorCode;

    fn code(&self) -> AuthErrorCode {
        match self {
            Self::Cancelled => AuthErrorCode::Cancelled,
            Self::TimedOut => AuthErrorCode::TimedOut,
            Self::NoXboxAccount => AuthErrorCode::NoXboxAccount,
            Self::ChildAccount => AuthErrorCode::ChildAccount,
            Self::RegionUnavailable => AuthErrorCode::RegionUnavailable,
            Self::AgeVerification => AuthErrorCode::AgeVerification,
            Self::Banned => AuthErrorCode::Banned,
            Self::TermsNotAccepted => AuthErrorCode::TermsNotAccepted,
            Self::NotOwned => AuthErrorCode::NotOwned,
            Self::SessionExpired => AuthErrorCode::SessionExpired,
            Self::AccountNotFound(_) => AuthErrorCode::AccountNotFound,
            Self::Network { .. } => AuthErrorCode::Network,
            Self::Service { .. } => AuthErrorCode::Service,
            Self::Internal(_) | Self::Db(_) => AuthErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::Service { step, .. } => Params::from([("step", step.to_string())]),
            _ => Params::new(),
        }
    }
}

impl AuthError {
    pub fn is_network(&self) -> bool {
        matches!(self, Self::Network { .. })
    }

    pub(crate) fn from_response(step: Step, status: u16, body: String) -> Self {
        #[derive(serde::Deserialize)]
        struct XboxError {
            #[serde(rename = "XErr")]
            xerr: u64,
        }

        #[derive(serde::Deserialize)]
        struct OAuthError {
            error: String,
        }

        if let Ok(XboxError { xerr }) = serde_json::from_str(&body) {
            match xerr {
                2_148_916_233 => return Self::NoXboxAccount,
                2_148_916_238 => return Self::ChildAccount,
                2_148_916_235 => return Self::RegionUnavailable,
                2_148_916_222 | 2_148_916_236 | 2_148_916_237 => return Self::AgeVerification,
                2_148_916_227 => return Self::Banned,
                2_148_916_234 => return Self::TermsNotAccepted,
                _ => {}
            }
        }

        match step {
            Step::Profile if status == 404 => Self::NotOwned,
            Step::OAuthRefresh
                if serde_json::from_str::<OAuthError>(&body)
                    .is_ok_and(|e| e.error == "invalid_grant") =>
            {
                Self::SessionExpired
            }
            _ => Self::Service { step, status, body },
        }
    }
}
