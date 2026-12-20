use common::http::{Client, RequestBuilder, send_with_retry};
use reqwest::multipart::{Form, Part};
use serde::Deserialize;
use serde_json::json;

use super::{Cape, SkinError, Texture, Variant};

const PROFILE: &str = "https://api.minecraftservices.com/minecraft/profile";

#[derive(Debug, Deserialize)]
pub(super) struct Profile {
    skins: Vec<ProfileSkin>,
    #[serde(default)]
    capes: Vec<ProfileCape>,
}

#[derive(Debug, Deserialize)]
pub(super) struct ProfileSkin {
    state: State,
    url: String,
    pub(super) variant: Variant,
}

#[derive(Debug, Deserialize)]
struct ProfileCape {
    id: String,
    state: State,
    url: String,
    alias: String,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
enum State {
    Active,
    Inactive,
}

impl Profile {
    pub(super) fn active_skin(&self) -> Option<&ProfileSkin> {
        self.skins.iter().find(|skin| skin.state == State::Active)
    }

    pub(super) fn capes(&self) -> Vec<Cape> {
        self.capes
            .iter()
            .map(|cape| Cape {
                id: cape.id.clone(),
                name: cape.alias.clone(),
                texture: https(&cape.url),
                equipped: cape.state == State::Active,
            })
            .collect()
    }
}

impl ProfileSkin {
    pub(super) fn key(&self) -> &str {
        self.url.rsplit('/').next().unwrap_or_default()
    }
}

pub(super) struct Mojang {
    http: Client,
}

impl Mojang {
    pub(super) fn new(http: Client) -> Self {
        Self { http }
    }

    pub(super) async fn profile(&self, token: &str) -> Result<Profile, SkinError> {
        let body = send(self.http.get(PROFILE).bearer_auth(token)).await?;
        serde_json::from_slice(&body)
            .map_err(|source| SkinError::InvalidResponse(source.to_string()))
    }

    pub(super) async fn wear(
        &self,
        token: &str,
        texture: &Texture,
        variant: Variant,
    ) -> Result<Profile, SkinError> {
        let request = self.http.post(format!("{PROFILE}/skins"));
        let request = match texture {
            Texture::Url(url) => request.json(&json!({ "variant": variant, "url": url })),
            Texture::Png(png) => {
                let file = Part::bytes(png.clone())
                    .file_name("skin.png")
                    .mime_str("image/png")
                    .map_err(SkinError::Network)?;
                let variant: &'static str = variant.into();
                request.multipart(Form::new().text("variant", variant).part("file", file))
            }
        };
        self.change(token, request).await
    }

    pub(super) async fn set_cape(
        &self,
        token: &str,
        cape: Option<&str>,
    ) -> Result<Profile, SkinError> {
        let url = format!("{PROFILE}/capes/active");
        let request = match cape {
            Some(id) => self.http.put(url).json(&json!({ "capeId": id })),
            None => self.http.delete(url),
        };
        self.change(token, request).await
    }

    pub(super) async fn texture(&self, skin: &ProfileSkin) -> Result<Vec<u8>, SkinError> {
        send(self.http.get(https(&skin.url))).await
    }

    async fn change(&self, token: &str, request: RequestBuilder) -> Result<Profile, SkinError> {
        let body = send(request.bearer_auth(token)).await?;
        match serde_json::from_slice(&body) {
            Ok(profile) => Ok(profile),
            Err(_) => self.profile(token).await,
        }
    }
}

async fn send(request: RequestBuilder) -> Result<Vec<u8>, SkinError> {
    let response = send_with_retry(request).await.map_err(SkinError::Network)?;
    let status = response.status();
    if !status.is_success() {
        return Err(SkinError::Service {
            status: status.as_u16(),
            body: response.text().await.unwrap_or_default(),
        });
    }
    Ok(response.bytes().await.map_err(SkinError::Network)?.to_vec())
}

fn https(url: &str) -> String {
    url.replacen("http://", "https://", 1)
}
