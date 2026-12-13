use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Requirement {
    pub component: Option<String>,
    #[serde(rename = "majorVersion")]
    pub major: u32,
}
