use serde::{Deserialize, Serialize};

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::EnumIter,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum Vendor {
    #[default]
    Mojang,
    Adoptium,
    Zulu,
}

impl Vendor {
    pub(crate) fn order(preferred: Self) -> Vec<Self> {
        std::iter::once(preferred)
            .chain(<Self as strum::IntoEnumIterator>::iter().filter(|vendor| *vendor != preferred))
            .collect()
    }
}
