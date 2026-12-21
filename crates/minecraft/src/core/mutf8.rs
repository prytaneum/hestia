const CONTINUATION: u16 = 0x3F;

pub(super) fn encode(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len());
    for unit in text.encode_utf16() {
        match unit {
            0x0001..=0x007F => bytes.push(low(unit)),
            0x0000 | 0x0080..=0x07FF => {
                bytes.push(0xC0 | low(unit >> 6));
                bytes.push(0x80 | low(unit & CONTINUATION));
            }
            _ => {
                bytes.push(0xE0 | low(unit >> 12));
                bytes.push(0x80 | low((unit >> 6) & CONTINUATION));
                bytes.push(0x80 | low(unit & CONTINUATION));
            }
        }
    }
    bytes
}

pub(super) fn decode(bytes: &[u8]) -> String {
    units(bytes).map_or_else(
        || String::from_utf8_lossy(bytes).into_owned(),
        |units| String::from_utf16_lossy(&units),
    )
}

fn units(bytes: &[u8]) -> Option<Vec<u16>> {
    let mut units = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let [first, tail @ ..] = rest {
        let (unit, tail) = match (first, tail) {
            (0x00..=0x7F, _) => (u16::from(*first), tail),
            (0xC0..=0xDF, [second, tail @ ..]) => {
                (u16::from(first & 0x1F) << 6 | continuation(*second)?, tail)
            }
            (0xE0..=0xEF, [second, third, tail @ ..]) => (
                u16::from(first & 0x0F) << 12 | continuation(*second)? << 6 | continuation(*third)?,
                tail,
            ),
            _ => return None,
        };
        units.push(unit);
        rest = tail;
    }
    Some(units)
}

fn continuation(byte: u8) -> Option<u16> {
    (byte & 0xC0 == 0x80).then(|| u16::from(byte) & CONTINUATION)
}

fn low(unit: u16) -> u8 {
    unit.to_le_bytes()[0]
}
