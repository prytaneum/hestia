use chrono::{DateTime, Utc};

pub(super) struct Era {
    drop: &'static str,
    since: &'static str,
    pub image: &'static str,
}

const ERAS: &[Era] = &[
    Era {
        drop: "1.0",
        since: "2009-01-01T00:00:00Z",
        image: "/v2/images/TipsforbeginnersAEM1640x824.png",
    },
    Era {
        drop: "1.20",
        since: "2023-06-02T00:00:00Z",
        image: "/v2/images/6UixrnNk4x0TP4XWaoo2kyTrailsAndTalesKeyartHero.jpeg",
    },
    Era {
        drop: "1.21",
        since: "2024-06-13T00:00:00Z",
        image: "/v2/images/MCVTrickyTrialsHero1640x758.jpeg",
    },
    Era {
        drop: "1.21.4",
        since: "2024-12-03T00:00:00Z",
        image: "/v2/images/MinecraftTheGardenAwakensLauncher1640x758.png",
    },
    Era {
        drop: "1.21.9",
        since: "2025-09-30T00:00:00Z",
        image: "/v2/images/MinecraftFallDropCampaignKeyArtMinecraftLauncherGameDropsOnly1640x758.png",
    },
    Era {
        drop: "1.21.11",
        since: "2025-12-09T00:00:00Z",
        image: "/v2/images/MinecraftMountsOfMayhemLauncher1640x758.png",
    },
    Era {
        drop: "26.3",
        since: "2026-09-15T00:00:00Z",
        image: "/v2/images/MinecraftWildernessBoundLauncher1640x758.png",
    },
    Era {
        drop: "26.4",
        since: "2026-12-08T00:00:00Z",
        image: "/v2/images/MinecraftDeepFreezeLauncher1640x758.png",
    },
];

impl Era {
    pub(super) fn of(game: &str, released: DateTime<Utc>) -> Option<&'static Self> {
        let index = ERAS.iter().rposition(|era| {
            era.since
                .parse::<DateTime<Utc>>()
                .is_ok_and(|since| since <= released)
        })?;
        let era = &ERAS[index];
        let newest = index + 1 == ERAS.len();
        (!newest || era.includes(game)).then_some(era)
    }

    fn includes(&self, game: &str) -> bool {
        game.strip_prefix(self.drop)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
    }
}
