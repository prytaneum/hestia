use common::error::ErrorCode;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum InstanceErrorCode {
    NotFound,
    InvalidName,
    VersionNotFound,
    LoaderNotFound,
    LoaderVersionNotFound,
    NoAccount,
    UnsupportedPlatform,
    Running,
    Network,
    Service,
    InvalidResponse,
    Internal,
}

impl ErrorCode for InstanceErrorCode {
    const DOMAIN: &'static str = "instance";
}
