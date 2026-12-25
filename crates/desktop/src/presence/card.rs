use chrono::{DateTime, Utc};
use minecraft::instance::{Instance, InstanceIcon, Modpack, Place};
use minecraft::loader::LoaderKind;

use super::settings::{PresenceSettings, PresenceStyle};

const FALLBACK_IMAGE: &str = "grass_block";
const TEXT_LIMIT: usize = 128;
const TEXT_MINIMUM: usize = 2;
const IMAGE_LIMIT: usize = 256;
const LINK_LIMIT: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Card {
    pub title: &'static str,
    pub details: Option<String>,
    pub state: String,
    pub image: Option<String>,
    pub link: Option<(&'static str, String)>,
    pub since: i64,
}

impl Card {
    pub(super) fn new(
        instance: &Instance,
        pack: Option<&Modpack>,
        place: Place,
        since: DateTime<Utc>,
        settings: PresenceSettings,
    ) -> Self {
        let pack = pack.filter(|_| settings.details);
        let platform = platform(instance, settings.style);
        Self {
            title: match settings.style {
                PresenceStyle::Minecraft => "Minecraft",
                PresenceStyle::Hestia => "Hestia",
            },
            details: settings.details.then(|| fit(&instance.name)),
            state: match place {
                Place::Menu => platform,
                Place::Singleplayer => format!("{platform} · Singleplayer"),
                Place::Multiplayer => format!("{platform} · Multiplayer"),
            },
            image: match settings.style {
                PresenceStyle::Hestia => None,
                PresenceStyle::Minecraft if settings.details => Some(image(instance, pack)),
                PresenceStyle::Minecraft => Some(FALLBACK_IMAGE.to_owned()),
            },
            link: pack
                .and_then(|pack| secure(pack.url.as_deref()?, LINK_LIMIT))
                .map(|url| ("View modpack", url)),
            since: since.timestamp_millis(),
        }
    }
}

fn image(instance: &Instance, pack: Option<&Modpack>) -> String {
    if let Some(InstanceIcon::Generated { symbol, .. }) = &instance.icon {
        return symbol.clone();
    }
    pack.and_then(|pack| secure(pack.icon_url.as_deref()?, IMAGE_LIMIT))
        .unwrap_or_else(|| FALLBACK_IMAGE.to_owned())
}

fn secure(url: &str, limit: usize) -> Option<String> {
    (url.starts_with("https://") && url.len() <= limit).then(|| url.to_owned())
}

fn fit(text: &str) -> String {
    let mut text: String = text.trim().chars().take(TEXT_LIMIT).collect();
    while text.chars().count() < TEXT_MINIMUM {
        text.push('\u{200b}');
    }
    text
}

fn platform(instance: &Instance, style: PresenceStyle) -> String {
    let version = &instance.game_version;
    let name = match instance.loader {
        LoaderKind::Vanilla if style == PresenceStyle::Minecraft => return version.clone(),
        LoaderKind::Vanilla => "Minecraft",
        LoaderKind::Fabric => "Fabric",
        LoaderKind::Quilt => "Quilt",
        LoaderKind::Forge => "Forge",
        LoaderKind::NeoForge => "NeoForge",
    };
    format!("{name} {version}")
}
