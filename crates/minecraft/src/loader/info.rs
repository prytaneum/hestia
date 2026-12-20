use serde::Serialize;

use super::LoaderKind;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderInfo {
    pub id: LoaderKind,
    pub name: &'static str,
    pub has_versions: bool,
}
