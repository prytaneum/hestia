use serde::Deserialize;

use super::Resolution;
use crate::instance::LoaderKind;
use crate::java::RuntimeId;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceUpdate {
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub java_runtime: Option<RuntimeId>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
}
