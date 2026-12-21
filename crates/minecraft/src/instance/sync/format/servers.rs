use std::collections::{HashMap, HashSet};
use std::io;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;

use super::Format;
use crate::core::nbt::{self, Field};
use crate::instance::sync::entry::Values;

const SERVERS: &[u8] = b"servers";
const ADDRESS: &[u8] = b"ip";
const HIDDEN: &[u8] = b"hidden";

pub struct Servers;

struct Row<'a> {
    address: Option<String>,
    payload: &'a [u8],
}

impl Format for Servers {
    fn file(&self) -> &'static str {
        "servers.dat"
    }

    fn removable(&self) -> bool {
        true
    }

    fn blank(&self, _data_version: Option<i32>) -> Vec<u8> {
        nbt::write_root(&[])
    }

    fn read(&self, file: &[u8]) -> io::Result<Values> {
        Ok(rows(&nbt::root(file)?)?
            .into_iter()
            .filter_map(|row| Some((row.address?, BASE64_STANDARD.encode(row.payload))))
            .collect())
    }

    fn write(&self, file: &[u8], values: &Values) -> io::Result<Vec<u8>> {
        let mut fields = nbt::root(file)?;
        let mut wanted: HashMap<&str, &str> = values
            .iter()
            .map(|(address, value)| (address.as_str(), value.as_str()))
            .collect();
        let mut servers = Vec::new();
        for row in rows(&fields)? {
            match row.address {
                None => servers.push(row.payload.to_vec()),
                Some(address) => {
                    if let Some(value) = wanted.remove(address.as_str()) {
                        servers.push(decode(value)?);
                    }
                }
            }
        }
        for (address, value) in values {
            if wanted.contains_key(address.as_str()) {
                servers.push(decode(value)?);
            }
        }

        let payload = nbt::write_list(&servers)?;
        let list = Field {
            name: SERVERS,
            tag: nbt::LIST,
            payload: &payload,
        };
        match fields.iter_mut().find(|field| field.name == SERVERS) {
            Some(field) => *field = list,
            None => fields.push(list),
        }
        Ok(nbt::write_root(&fields))
    }
}

fn rows<'a>(fields: &[Field<'a>]) -> io::Result<Vec<Row<'a>>> {
    let Some(servers) = fields
        .iter()
        .find(|field| field.name == SERVERS && field.tag == nbt::LIST)
    else {
        return Ok(Vec::new());
    };
    let mut seen = HashSet::new();
    nbt::list(servers.payload)?
        .into_iter()
        .map(|payload| {
            let server = nbt::compound(payload)?;
            let hidden = server
                .iter()
                .any(|field| field.name == HIDDEN && field.flag());
            let address = server
                .iter()
                .find(|field| field.name == ADDRESS)
                .and_then(Field::text)
                .filter(|address| !hidden && seen.insert(address.clone()));
            Ok(Row { address, payload })
        })
        .collect()
}

fn decode(value: &str) -> io::Result<Vec<u8>> {
    BASE64_STANDARD.decode(value).map_err(io::Error::other)
}
