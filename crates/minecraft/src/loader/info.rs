use serde::Serialize;
use ts_rs::TS;

use super::LoaderKind;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LoaderInfo {
    pub id: LoaderKind,
    pub name: &'static str,
    pub has_versions: bool,
}
