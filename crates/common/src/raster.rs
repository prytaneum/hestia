//! Reads the header of a PNG or WebP without decoding it, so a small file that declares huge
//! dimensions is refused before anything decodes it.

const MIN_SIDE: u32 = 32;
const MAX_SIDE: u32 = 512;
pub const MAX_BYTES: u64 = 256 << 10;

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const VP8_START_CODE: &[u8] = &[0x9d, 0x01, 0x2a];
const VP8L_SIGNATURE: u8 = 0x2f;
const VP8X_ANIMATION: u8 = 0x02;

/// What the header says the image is, whatever its file is named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Webp,
}

impl Format {
    /// The extension a file of this format must carry, without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Webp => "webp",
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RasterError {
    #[error("it is neither a PNG nor a WebP image")]
    Unknown,
    #[error("its header is truncated or malformed")]
    Malformed,
    #[error("an animated PNG or WebP is not allowed")]
    Animated,
    #[error("it is {width}x{height} pixels and must be square")]
    NotSquare { width: u32, height: u32 },
    #[error("its sides are {0} pixels and must be {MIN_SIDE} to {MAX_SIDE}")]
    Side(u32),
    #[error("it is larger than {MAX_BYTES} bytes")]
    TooLarge,
}

fn le(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .rev()
        .fold(0, |value, byte| (value << 8) | u32::from(*byte))
}

fn png(bytes: &[u8]) -> Result<(u32, u32), RasterError> {
    match bytes.get(8..24) {
        Some(header) if &header[4..8] == b"IHDR" => {
            if animated_png(bytes) {
                return Err(RasterError::Animated);
            }
            Ok((
                u32::from_be_bytes(header[8..12].try_into().expect("four bytes")),
                u32::from_be_bytes(header[12..16].try_into().expect("four bytes")),
            ))
        }
        _ => Err(RasterError::Malformed),
    }
}

fn animated_png(bytes: &[u8]) -> bool {
    let mut at = PNG_SIGNATURE.len();
    while let Some(header) = bytes.get(at..).and_then(|rest| rest.get(..8)) {
        match &header[4..8] {
            b"acTL" => return true,
            b"IDAT" => return false,
            _ => {}
        }
        let length = u32::from_be_bytes(header[..4].try_into().expect("four bytes"));
        at = at.saturating_add(length as usize).saturating_add(12);
    }
    false
}

fn webp(bytes: &[u8]) -> Result<(u32, u32), RasterError> {
    let (Some(kind), Some(chunk)) = (bytes.get(12..16), bytes.get(20..)) else {
        return Err(RasterError::Malformed);
    };
    match kind {
        b"VP8 " if chunk.len() >= 10 && chunk[3..6] == *VP8_START_CODE => {
            Ok((le(&chunk[6..8]) & 0x3fff, le(&chunk[8..10]) & 0x3fff))
        }
        b"VP8L" if chunk.len() >= 5 && chunk[0] == VP8L_SIGNATURE => {
            let packed = le(&chunk[1..5]);
            Ok(((packed & 0x3fff) + 1, ((packed >> 14) & 0x3fff) + 1))
        }
        b"VP8X" if chunk.len() >= 10 => match chunk[0] & VP8X_ANIMATION {
            0 => Ok((le(&chunk[4..7]) + 1, le(&chunk[7..10]) + 1)),
            _ => Err(RasterError::Animated),
        },
        _ => Err(RasterError::Malformed),
    }
}

/// The format of an image that is square, `MIN_SIDE` to `MAX_SIDE` pixels per side and at most
/// `MAX_BYTES`.
pub fn icon(bytes: &[u8]) -> Result<Format, RasterError> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(RasterError::TooLarge);
    }
    let (format, (width, height)) = if bytes.starts_with(PNG_SIGNATURE) {
        (Format::Png, png(bytes)?)
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        (Format::Webp, webp(bytes)?)
    } else {
        return Err(RasterError::Unknown);
    };
    if width != height {
        return Err(RasterError::NotSquare { width, height });
    }
    match (MIN_SIDE..=MAX_SIDE).contains(&width) {
        true => Ok(format),
        false => Err(RasterError::Side(width)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = PNG_SIGNATURE.to_vec();
        bytes.extend([0, 0, 0, 13]);
        bytes.extend(b"IHDR");
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0]);
        bytes
    }

    fn riff(chunk: &[u8], payload: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
        bytes.extend(chunk);
        bytes.extend((payload.len() as u32).to_le_bytes());
        bytes.extend(payload);
        bytes
    }

    fn vp8(width: u32, height: u32) -> Vec<u8> {
        let mut payload = vec![0x10, 0, 0];
        payload.extend(VP8_START_CODE);
        payload.extend((width as u16).to_le_bytes());
        payload.extend((height as u16).to_le_bytes());
        riff(b"VP8 ", &payload)
    }

    fn vp8l(width: u32, height: u32) -> Vec<u8> {
        let packed = (width - 1) | ((height - 1) << 14);
        let mut payload = vec![VP8L_SIGNATURE];
        payload.extend(packed.to_le_bytes());
        riff(b"VP8L", &payload)
    }

    fn vp8x(width: u32, height: u32, flags: u8) -> Vec<u8> {
        let mut payload = vec![flags, 0, 0, 0];
        payload.extend(&(width - 1).to_le_bytes()[..3]);
        payload.extend(&(height - 1).to_le_bytes()[..3]);
        riff(b"VP8X", &payload)
    }

    #[test]
    fn the_header_decides_and_nothing_is_decoded() {
        type Make = fn(u32, u32) -> Vec<u8>;
        let makers: [(&str, Make, Format); 4] = [
            ("png", png_of, Format::Png),
            ("vp8", vp8, Format::Webp),
            ("vp8l", vp8l, Format::Webp),
            ("vp8x", |w, h| vp8x(w, h, 0), Format::Webp),
        ];
        for (name, make, format) in makers {
            for side in [32, 256, 512] {
                assert_eq!(icon(&make(side, side)), Ok(format), "{name} {side}");
            }
            assert_eq!(
                icon(&make(64, 32)),
                Err(RasterError::NotSquare {
                    width: 64,
                    height: 32
                }),
                "{name}"
            );
            for side in [31, 513] {
                assert_eq!(
                    icon(&make(side, side)),
                    Err(RasterError::Side(side)),
                    "{name}"
                );
            }
            let whole = make(64, 64);
            let header = if format == Format::Png {
                24
            } else {
                whole.len()
            };
            for cut in 0..header {
                assert!(icon(&whole[..cut]).is_err(), "{name} cut at {cut}");
            }
        }
        assert_eq!(
            icon(&vp8x(64, 64, VP8X_ANIMATION)),
            Err(RasterError::Animated)
        );
        let mut apng = png_of(64, 64);
        apng.extend([0; 4]);
        apng.extend([0, 0, 0, 8]);
        apng.extend(b"acTL");
        assert_eq!(icon(&apng), Err(RasterError::Animated));
        assert_eq!(icon(b"GIF89a"), Err(RasterError::Unknown));
        assert_eq!(
            icon(&vec![0; MAX_BYTES as usize + 1]),
            Err(RasterError::TooLarge)
        );
    }
}
