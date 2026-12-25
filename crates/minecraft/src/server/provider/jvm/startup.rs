use regex::{Captures, Regex};

use crate::content::{ContentKind, LEVEL};
use crate::core::properties::Properties;
use crate::server::Sample;
use crate::server::properties::{FILE, PORT_KEY};
use crate::server::provider::{Certainty, Recognised};
use crate::server::worlds::is_dimension;

const LOG: &str = "logs/latest.log";
const VANILLA: &str = r"Starting minecraft server version (?<game>\S+)";
const BUKKITS: [&str; 2] = [
    r"This server is running CraftBukkit version \S*?-(?<name>\w+Spigot)\b",
    r"This server is running (?<name>\S+) version",
];
const CONTENT: [(ContentKind, &str); 2] =
    [(ContentKind::Plugin, "plugins"), (ContentKind::Mod, "mods")];

pub(super) const EVIDENCE: &[&str] = &[FILE, LOG];

pub(super) struct Startup {
    line: Option<Regex>,
    game: Regex,
    replaces: Vec<Regex>,
}

impl Startup {
    pub(super) fn vanilla() -> Self {
        Self {
            line: None,
            game: regex(VANILLA),
            replaces: Vec::new(),
        }
    }

    pub(super) fn exact(line: &str) -> Self {
        Self {
            line: Some(regex(line)),
            ..Self::vanilla()
        }
    }

    pub(super) fn bukkit(name: &str) -> Self {
        Self::exact(&format!(
            r"This server is running {name} version \S+?-(?<version>\d+)\b"
        ))
    }

    pub(super) fn built(name: &str) -> Self {
        Self::exact(&format!(
            r"This server is running \S+ version (?:git|(?<version>\S+?))-{name}-"
        ))
    }

    pub(super) fn replacing_bukkits(self) -> Self {
        Self {
            replaces: BUKKITS.into_iter().map(regex).collect(),
            ..self
        }
    }

    pub(super) fn recognise(&self, sample: &Sample) -> Option<Recognised> {
        let properties = Properties::decode(sample.read(FILE)?.as_bytes());
        let log = sample.read(LOG).unwrap_or_default();
        let line = self.line.as_ref().and_then(|line| line.captures(log));
        let game = self.game.captures(log);
        let replaced = self.replaces.iter().find_map(|line| line.captures(log));
        let certainty = match (&line, replaced) {
            (Some(_), _) => Certainty::Exact,
            (None, Some(replaced)) => Certainty::Replaces(replaced["name"].to_owned()),
            (None, None) if self.line.is_none() && game.is_some() => Certainty::Likely,
            (None, None) => Certainty::Possible,
        };
        let part = |found: &Option<Captures<'_>>, name| {
            Some(found.as_ref()?.name(name)?.as_str().to_owned())
        };
        Some(Recognised {
            certainty,
            software_version: part(&line, "version"),
            game_version: part(&line, "game").or_else(|| part(&game, "game")),
            port: properties
                .get(PORT_KEY)
                .and_then(|port| port.trim().parse().ok()),
            worlds: worlds(sample),
            content: CONTENT
                .into_iter()
                .map(|(kind, folder)| {
                    let files = sample.files_in(folder);
                    (kind, files.filter(|name| kind.accepts(name, false)).count())
                })
                .filter(|(_, count)| *count > 0)
                .collect(),
        })
    }
}

fn worlds(sample: &Sample) -> Vec<String> {
    let names: Vec<String> = sample
        .files
        .iter()
        .filter_map(|file| file.split_once('/'))
        .filter(|(_, file)| *file == LEVEL)
        .map(|(world, _)| world.to_owned())
        .collect();
    names
        .iter()
        .filter(|name| !is_dimension(name, &names))
        .cloned()
        .collect()
}

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("server software patterns are valid")
}
