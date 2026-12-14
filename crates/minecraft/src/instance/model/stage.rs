use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Stage {
    Resolving,
    Java { done: u64, total: u64 },
    Downloading { done: u64, total: u64 },
    Starting,
}
