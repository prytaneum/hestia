use common::error::{CommonErrorCode, ErrorPayload};
use db::settings::Setting;
use db::{Database, Repository};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use ts_rs::TS;

const KEY: &str = "discord.presence";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PresenceStyle {
    #[default]
    Minecraft,
    Hestia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct PresenceSettings {
    pub enabled: bool,
    pub style: PresenceStyle,
    pub details: bool,
}

impl Default for PresenceSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            style: PresenceStyle::default(),
            details: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
pub struct PresenceInfo {
    pub settings: PresenceSettings,
    pub detection: bool,
}

pub struct Presence {
    db: Database,
    settings: watch::Sender<PresenceSettings>,
}

impl Presence {
    pub(super) async fn load(db: Database) -> Self {
        let settings = match db.settings().get(&KEY.to_owned()).await {
            Ok(Some(Setting { value, .. })) => serde_json::from_str(&value)
                .inspect_err(|error| tracing::warn!(%error, "invalid presence setting"))
                .unwrap_or_default(),
            Ok(None) => PresenceSettings::default(),
            Err(error) => {
                tracing::warn!(%error, "presence setting unavailable");
                PresenceSettings::default()
            }
        };
        Self {
            db,
            settings: watch::Sender::new(settings),
        }
    }

    pub(super) fn info(&self) -> PresenceInfo {
        PresenceInfo {
            settings: *self.settings.borrow(),
            detection: cfg!(windows),
        }
    }

    pub(super) fn subscribe(&self) -> watch::Receiver<PresenceSettings> {
        self.settings.subscribe()
    }

    pub(super) async fn save(&self, settings: PresenceSettings) -> Result<(), ErrorPayload> {
        let value = serde_json::to_string(&settings).map_err(|error| internal(&error))?;
        self.db
            .settings()
            .upsert(&Setting {
                key: KEY.to_owned(),
                value,
            })
            .await
            .map_err(|error| internal(&error))?;
        self.settings.send_replace(settings);
        tracing::info!(?settings, "presence settings saved");
        Ok(())
    }

    pub fn wants_detection(&self) -> bool {
        let settings = self.settings.borrow();
        settings.enabled && settings.style == PresenceStyle::Minecraft
    }
}

fn internal(error: &impl std::error::Error) -> ErrorPayload {
    ErrorPayload::new(CommonErrorCode::Internal, error.to_string())
}
