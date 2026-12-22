use common::error::ErrorCode;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum StorageErrorCode {
    NotAbsolute,
    SameAsCurrent,
    Overlaps,
    NotADirectory,
    NotEmpty,
    NotWritable,
    Locked,
    EnvOverride,
    Busy,
    UnsupportedLayout,
    Verification,
    NoUserDir,
    DaemonRestart,
    Internal,
}

impl ErrorCode for StorageErrorCode {
    const DOMAIN: &'static str = "storage";
}
