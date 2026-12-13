use crate::error::ErrorCode;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum DownloadErrorCode {
    Network,
    Status,
    Integrity,
    Stalled,
    Internal,
}

impl ErrorCode for DownloadErrorCode {
    const DOMAIN: &'static str = "download";
}
