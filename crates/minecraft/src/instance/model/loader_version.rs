use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct LoaderVersion {
    pub id: String,
    pub stable: bool,
}
