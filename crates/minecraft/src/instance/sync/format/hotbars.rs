use std::collections::HashMap;
use std::io;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;

use super::Format;
use crate::core::nbt::{self, Field};
use crate::instance::sync::entry::Values;

const DATA_VERSION: &[u8] = b"DataVersion";
const NAMED_ITEMS: i32 = 1451;
const ITEM_COMPONENTS: i32 = 3819;

pub struct Hotbars;

impl Format for Hotbars {
    fn file(&self) -> &'static str {
        "hotbar.nbt"
    }

    fn covers(&self, file: &[u8], key: &str) -> bool {
        nbt::root(file).is_ok_and(|fields| key.starts_with(&prefix(&fields)))
    }

    fn blank(&self, data_version: Option<i32>) -> Vec<u8> {
        let payload = data_version.unwrap_or_default().to_be_bytes();
        let version = Field {
            name: DATA_VERSION,
            tag: nbt::INT,
            payload: &payload,
        };
        nbt::write_root(if data_version.is_some() {
            std::slice::from_ref(&version)
        } else {
            &[]
        })
    }

    fn read(&self, file: &[u8]) -> io::Result<Values> {
        let fields = nbt::root(file)?;
        let prefix = prefix(&fields);
        Ok(fields
            .iter()
            .filter(|field| field.tag == nbt::LIST)
            .map(|field| {
                (
                    format!("{prefix}{}", String::from_utf8_lossy(field.name)),
                    BASE64_STANDARD.encode(field.payload),
                )
            })
            .collect())
    }

    fn write(&self, file: &[u8], values: &Values) -> io::Result<Vec<u8>> {
        let mut fields = nbt::root(file)?;
        let prefix = prefix(&fields);
        let hotbars: HashMap<&str, Vec<u8>> = values
            .iter()
            .filter_map(|(key, value)| Some((key.strip_prefix(&prefix)?, value)))
            .map(|(slot, value)| {
                let payload = BASE64_STANDARD.decode(value).map_err(io::Error::other)?;
                Ok((slot, payload))
            })
            .collect::<io::Result<_>>()?;
        for (slot, payload) in &hotbars {
            let hotbar = Field {
                name: slot.as_bytes(),
                tag: nbt::LIST,
                payload,
            };
            match fields.iter_mut().find(|field| field.name == hotbar.name) {
                Some(field) => *field = hotbar,
                None => fields.push(hotbar),
            }
        }
        Ok(nbt::write_root(&fields))
    }
}

fn prefix(fields: &[Field<'_>]) -> String {
    let version = fields
        .iter()
        .find(|field| field.name == DATA_VERSION)
        .and_then(Field::int)
        .unwrap_or_default();
    let items = match version {
        ITEM_COMPONENTS.. => "components",
        NAMED_ITEMS.. => "tags",
        _ => "legacy",
    };
    format!("{items}/")
}
