use std::path::Path;
use ts_rs::TS;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Serialize, Serializer};

use super::SkinError;

const PNG_HEADER: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
const WIDTH: u32 = 64;
const HEIGHTS: [u32; 2] = [64, 32];

#[derive(Debug, Clone)]
pub enum Texture {
    Url(String),
    Png(Vec<u8>),
}

impl Serialize for Texture {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Url(url) => serializer.serialize_str(url),
            Self::Png(png) => serializer.collect_str(&format_args!(
                "data:image/png;base64,{}",
                STANDARD.encode(png)
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct TextureFile {
    pub name: String,
    #[ts(type = "string")]
    pub texture: Texture,
}

impl TextureFile {
    pub(super) async fn read(path: &Path) -> Result<Self, SkinError> {
        let png = read_png(path).await?;
        Ok(Self {
            name: lossy(path.file_stem()),
            texture: Texture::Png(png),
        })
    }
}

pub(super) async fn read_png(path: &Path) -> Result<Vec<u8>, SkinError> {
    let png = tokio::fs::read(path).await.map_err(SkinError::io(path))?;
    let (width, height) =
        dimensions(&png).ok_or_else(|| SkinError::NotAPng(lossy(path.file_name())))?;
    if width == WIDTH && HEIGHTS.contains(&height) {
        Ok(png)
    } else {
        Err(SkinError::UnsupportedSize { width, height })
    }
}

fn dimensions(png: &[u8]) -> Option<(u32, u32)> {
    let (width, rest) = png.strip_prefix(PNG_HEADER)?.split_first_chunk()?;
    let (height, _) = rest.split_first_chunk()?;
    Some((u32::from_be_bytes(*width), u32::from_be_bytes(*height)))
}

fn lossy(name: Option<&std::ffi::OsStr>) -> String {
    name.unwrap_or_default().to_string_lossy().into_owned()
}
