use super::ErrorCode;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum CommonErrorCode {
    Internal,
    Unknown,
}

impl ErrorCode for CommonErrorCode {
    const DOMAIN: &'static str = "common";
}
