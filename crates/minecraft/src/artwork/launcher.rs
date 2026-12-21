use std::path::PathBuf;
use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use chrono::{DateTime, Utc};
use common::http::Client;
use serde::Deserialize;

use super::era::Era;
use crate::core::cache::Cache;
use crate::core::fs;
use crate::game::GameError;

const ORIGIN: &str = "https://launchercontent.mojang.com";
const FEED: &str = "/v2/games.json";
const FEED_FILE: &str = "games.json";
const FEED_TTL: Duration = Duration::from_secs(6 * 60 * 60);
const PRODUCT: &str = "java";
const MAX_IMAGE: usize = 16 * 1024 * 1024;

pub struct LauncherArt {
    cache: Cache,
}

#[derive(Deserialize)]
struct Feed {
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    product_id: String,
    #[serde(default)]
    hero_image: Option<HeroImage>,
}

#[derive(Deserialize)]
struct HeroImage {
    url: String,
}

impl LauncherArt {
    pub fn new(http: Client, cache: PathBuf) -> Self {
        Self {
            cache: Cache::new(cache, http),
        }
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub async fn hero(
        &self,
        game: Option<(&str, DateTime<Utc>)>,
    ) -> Result<Option<String>, GameError> {
        if let Some(era) = game.and_then(|(game, released)| Era::of(game, released)) {
            match self.image(era.image).await {
                Ok(Some(image)) => return Ok(Some(image)),
                Ok(None) => {}
                Err(error) => tracing::warn!(%error, "version artwork unavailable"),
            }
        }
        match self.current().await? {
            Some(url) => self.image(&url).await,
            None => Ok(None),
        }
    }

    async fn current(&self) -> Result<Option<String>, GameError> {
        let feed: Feed = self
            .cache
            .json(&format!("{ORIGIN}{FEED}"), FEED_FILE, Some(FEED_TTL))
            .await?;
        Ok(feed
            .entries
            .into_iter()
            .find(|entry| entry.product_id == PRODUCT)
            .and_then(|entry| entry.hero_image)
            .map(|image| image.url))
    }

    async fn image(&self, url: &str) -> Result<Option<String>, GameError> {
        let name = url.rsplit('/').next().unwrap_or_default();
        if !url.starts_with('/') || !fs::is_single(name) {
            return Err(GameError::UnsafePath(url.to_owned()));
        }
        let bytes = self
            .cache
            .bytes(&format!("{ORIGIN}{url}"), &format!("images/{name}"))
            .await?;
        if bytes.len() > MAX_IMAGE {
            return Ok(None);
        }
        Ok(image::guess_format(&bytes).ok().map(|format| {
            format!(
                "data:{};base64,{}",
                format.to_mime_type(),
                BASE64_STANDARD.encode(&bytes)
            )
        }))
    }
}
