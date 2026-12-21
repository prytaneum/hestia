use std::io;

use super::mutf8;

pub const END: u8 = 0;
pub const BYTE: u8 = 1;
pub const INT: u8 = 3;
pub const STRING: u8 = 8;
pub const LIST: u8 = 9;
pub const COMPOUND: u8 = 10;

const MAX_DEPTH: usize = 512;

#[derive(Clone, Copy)]
pub struct Field<'a> {
    pub name: &'a [u8],
    pub tag: u8,
    pub payload: &'a [u8],
}

impl Field<'_> {
    pub fn int(&self) -> Option<i32> {
        (self.tag == INT).then_some(i32::from_be_bytes(self.payload.try_into().ok()?))
    }

    pub fn flag(&self) -> bool {
        self.tag == BYTE && self.payload != [0]
    }

    pub fn text(&self) -> Option<String> {
        (self.tag == STRING).then(|| mutf8::decode(&self.payload[2..]))
    }
}

pub fn root(bytes: &[u8]) -> io::Result<Vec<Field<'_>>> {
    let mut cursor = Cursor { bytes, at: 0 };
    if cursor.byte()? != COMPOUND {
        return Err(invalid());
    }
    cursor.name()?;
    cursor.fields()
}

pub fn compound(payload: &[u8]) -> io::Result<Vec<Field<'_>>> {
    Cursor {
        bytes: payload,
        at: 0,
    }
    .fields()
}

pub fn list(payload: &[u8]) -> io::Result<Vec<&[u8]>> {
    let mut cursor = Cursor {
        bytes: payload,
        at: 0,
    };
    let tag = cursor.byte()?;
    (0..cursor.length()?).map(|_| cursor.payload(tag)).collect()
}

pub fn string(text: &str) -> io::Result<Vec<u8>> {
    let encoded = mutf8::encode(text);
    let mut bytes = u16::try_from(encoded.len())
        .map_err(io::Error::other)?
        .to_be_bytes()
        .to_vec();
    bytes.extend(encoded);
    Ok(bytes)
}

pub fn write_root(fields: &[Field<'_>]) -> Vec<u8> {
    let mut bytes = vec![COMPOUND, 0, 0];
    bytes.extend(write_compound(fields));
    bytes
}

pub fn write_compound(fields: &[Field<'_>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for field in fields {
        bytes.push(field.tag);
        bytes.extend(
            u16::try_from(field.name.len())
                .unwrap_or_default()
                .to_be_bytes(),
        );
        bytes.extend(field.name);
        bytes.extend(field.payload);
    }
    bytes.push(END);
    bytes
}

pub fn write_list(compounds: &[Vec<u8>]) -> io::Result<Vec<u8>> {
    let mut bytes = vec![if compounds.is_empty() { END } else { COMPOUND }];
    bytes.extend(
        i32::try_from(compounds.len())
            .map_err(io::Error::other)?
            .to_be_bytes(),
    );
    bytes.extend(compounds.iter().flatten());
    Ok(bytes)
}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let end = self.at.checked_add(count).ok_or_else(invalid)?;
        let taken = self.bytes.get(self.at..end).ok_or_else(invalid)?;
        self.at = end;
        Ok(taken)
    }

    fn byte(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn length(&mut self) -> io::Result<usize> {
        let bytes = self.take(4)?.try_into().map_err(io::Error::other)?;
        Ok(usize::try_from(i32::from_be_bytes(bytes)).unwrap_or_default())
    }

    fn name(&mut self) -> io::Result<&'a [u8]> {
        let bytes = self.take(2)?.try_into().map_err(io::Error::other)?;
        self.take(u16::from_be_bytes(bytes).into())
    }

    fn fields(&mut self) -> io::Result<Vec<Field<'a>>> {
        let mut fields = Vec::new();
        loop {
            let tag = self.byte()?;
            if tag == END {
                return Ok(fields);
            }
            fields.push(Field {
                name: self.name()?,
                tag,
                payload: self.payload(tag)?,
            });
        }
    }

    fn payload(&mut self, tag: u8) -> io::Result<&'a [u8]> {
        let start = self.at;
        self.skip(tag, 0)?;
        Ok(&self.bytes[start..self.at])
    }

    fn skip(&mut self, tag: u8, depth: usize) -> io::Result<()> {
        if depth > MAX_DEPTH {
            return Err(invalid());
        }
        let size = match tag {
            1 => 1,
            2 => 2,
            3 | 5 => 4,
            4 | 6 => 8,
            7 => self.length()?,
            STRING => {
                self.name()?;
                0
            }
            LIST => {
                let inner = self.byte()?;
                for _ in 0..self.length()? {
                    self.skip(inner, depth + 1)?;
                }
                0
            }
            COMPOUND => loop {
                let inner = self.byte()?;
                if inner == END {
                    break 0;
                }
                self.name()?;
                self.skip(inner, depth + 1)?;
            },
            11 => self.length()?.saturating_mul(4),
            12 => self.length()?.saturating_mul(8),
            _ => return Err(invalid()),
        };
        self.take(size)?;
        Ok(())
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid NBT data")
}
