use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LaunchWarning {
    JavaMismatch { expected: u32, found: u32 },
}
