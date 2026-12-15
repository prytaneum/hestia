use serde::{Deserialize, Serialize};

const CLIENT: &str = "client";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Processor {
    pub jar: String,
    #[serde(default)]
    pub classpath: Vec<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<Vec<String>>,
}

impl Processor {
    pub(crate) fn runs_on_client(&self) -> bool {
        self.sides
            .as_ref()
            .is_none_or(|sides| sides.iter().any(|side| side == CLIENT))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SidedData {
    pub client: String,
    pub server: String,
}
