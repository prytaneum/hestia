use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use common::http::{Client, send_with_retry};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use super::{PlayerLook, PlayerProfile, ProfileError};
use crate::skins::Variant;

const BY_NAME: &str = "https://api.mojang.com/users/profiles/minecraft";
const BY_ID: &str = "https://sessionserver.mojang.com/session/minecraft/profile";
const MAX_NAME_CHARS: usize = 16;
const NOT_FOUND: u16 = 404;

#[derive(Clone)]
pub struct Profiles {
    http: Client,
}

#[derive(Deserialize)]
struct Session {
    properties: Vec<Property>,
}

#[derive(Deserialize)]
struct Property {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct Appearance {
    textures: Textures,
}

#[derive(Deserialize)]
#[serde(rename_all = "UPPERCASE")]
struct Textures {
    skin: Option<Texture>,
    cape: Option<Texture>,
}

#[derive(Deserialize)]
struct Texture {
    url: String,
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Metadata {
    model: Option<Variant>,
}

impl Profiles {
    pub fn new(http: Client) -> Self {
        Self { http }
    }

    pub async fn find(&self, name: &str) -> Result<Option<PlayerProfile>, ProfileError> {
        let valid = name.len() <= MAX_NAME_CHARS
            && !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
        if !valid {
            return Ok(None);
        }
        self.get(&format!("{BY_NAME}/{name}")).await
    }

    pub async fn look(&self, uuid: Uuid) -> Result<Option<PlayerLook>, ProfileError> {
        let url = format!("{BY_ID}/{}", uuid.simple());
        let Some(session) = self.get::<Session>(&url).await? else {
            return Ok(None);
        };
        let Some(property) = session
            .properties
            .into_iter()
            .find(|property| property.name == "textures")
        else {
            return Ok(None);
        };
        let decoded = BASE64_STANDARD
            .decode(property.value)
            .map_err(ProfileError::invalid)?;
        let Textures { skin, cape } = serde_json::from_slice::<Appearance>(&decoded)
            .map_err(ProfileError::invalid)?
            .textures;
        Ok(skin.map(|skin| PlayerLook {
            variant: skin
                .metadata
                .and_then(|metadata| metadata.model)
                .unwrap_or(Variant::Classic),
            texture: https(&skin.url),
            cape: cape.map(|cape| https(&cape.url)),
        }))
    }

    async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<Option<T>, ProfileError> {
        let response = send_with_retry(self.http.get(url))
            .await
            .map_err(ProfileError::Network)?;
        let status = response.status();
        if status.as_u16() == NOT_FOUND {
            return Ok(None);
        }
        if !status.is_success() {
            return Err(ProfileError::Service(status.as_u16()));
        }
        let body = response.bytes().await.map_err(ProfileError::Network)?;
        if body.is_empty() {
            return Ok(None);
        }
        serde_json::from_slice(&body)
            .map(Some)
            .map_err(ProfileError::invalid)
    }
}

fn https(url: &str) -> String {
    url.replacen("http://", "https://", 1)
}
