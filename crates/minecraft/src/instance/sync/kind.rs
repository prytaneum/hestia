use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::format::{Commands, Format, Hotbars, Options, Servers};

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumIter,
    strum::IntoStaticStr,
    TS,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum SyncKind {
    Options,
    Servers,
    Commands,
    Hotbars,
    ResourcePacks,
}

impl SyncKind {
    pub(super) fn format(self) -> Option<&'static dyn Format> {
        match self {
            Self::Options => Some(&Options),
            Self::Servers => Some(&Servers),
            Self::Commands => Some(&Commands),
            Self::Hotbars => Some(&Hotbars),
            Self::ResourcePacks => None,
        }
    }
}
