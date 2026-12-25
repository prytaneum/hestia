mod arguments;
mod builder;
mod credentials;
mod detection;
mod quick_play;
mod quick_play_target;

pub(crate) use arguments::classpath;
use arguments::{JvmOptions, Placeholders, jvm_arguments, legacy_game_arguments, render};
pub use builder::Resolution;
pub(crate) use builder::{LaunchSettings, Prepare, prepare};
pub(crate) use credentials::Credentials;
use credentials::{ACCESS_TOKEN, SESSION};
pub(crate) use detection::make_detectable;
pub use quick_play::QuickPlay;
pub(crate) use quick_play_target::{QuickPlayTarget, escape, is_safe};
