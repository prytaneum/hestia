use chrono::{DateTime, TimeZone, Utc};
use serde::Serialize;
use ts_rs::TS;

use super::{Argument, VersionInfo};

const WORLD_FEATURE: &str = "is_quick_play_singleplayer";
const USERNAME: &str = "--username";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuickPlayArguments {
    Modern { unescaped: bool },
    Server,
    Injected,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
pub struct QuickPlaySupport {
    pub world: bool,
    pub server: bool,
}

impl From<QuickPlayArguments> for QuickPlaySupport {
    fn from(arguments: QuickPlayArguments) -> Self {
        Self {
            world: matches!(arguments, QuickPlayArguments::Modern { .. }),
            server: arguments != QuickPlayArguments::None,
        }
    }
}

impl VersionInfo {
    pub(crate) fn quick_play(&self) -> QuickPlayArguments {
        let game = self
            .arguments
            .as_ref()
            .map_or(&[][..], |arguments| arguments.game.as_slice());
        if game.iter().any(mentions_worlds) {
            return QuickPlayArguments::Modern {
                unescaped: self
                    .release_time
                    .is_some_and(|released| released >= first_unescaped()),
            };
        }
        let named = game
            .iter()
            .any(|argument| matches!(argument, Argument::Plain(value) if value == USERNAME))
            || self
                .minecraft_arguments
                .as_deref()
                .is_some_and(|legacy| legacy.split(' ').any(|value| value == USERNAME));
        if named {
            QuickPlayArguments::Server
        } else if self
            .release_time
            .is_some_and(|released| released >= first_multiplayer())
        {
            QuickPlayArguments::Injected
        } else {
            QuickPlayArguments::None
        }
    }
}

fn mentions_worlds(argument: &Argument) -> bool {
    match argument {
        Argument::Plain(_) => false,
        Argument::Conditional { rules, .. } => rules.iter().any(|rule| {
            rule.features
                .as_ref()
                .is_some_and(|features| features.contains_key(WORLD_FEATURE))
        }),
    }
}

fn first_multiplayer() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2010, 8, 3, 22, 0, 0)
        .single()
        .unwrap_or_default()
}

fn first_unescaped() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2023, 9, 5, 12, 6, 20)
        .single()
        .unwrap_or_default()
}
