use common::error::ErrorCode;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum JavaErrorCode {
    UnsupportedPlatform,
    NotAvailable,
    NotFound,
    InvalidRuntime,
    ProbeTimedOut,
    Network,
    Service,
    InvalidResponse,
    Internal,
}

impl ErrorCode for JavaErrorCode {
    const DOMAIN: &'static str = "java";
}
