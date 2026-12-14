use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Usage {
    pub time: i64,
    pub cpu: f32,
    pub memory: u64,
}
