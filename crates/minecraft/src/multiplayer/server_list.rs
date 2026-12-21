use std::collections::HashSet;
use std::io;
use std::path::Path;

use super::{MultiplayerError, NewServer, ResourcePackPolicy, SavedServer, ServerAddress};
use crate::core::fs;
use crate::core::nbt::{self, Field};

const FILE: &str = "servers.dat";
const MAX_SIZE: u64 = 16 * 1024 * 1024;
const MAX_NAME: usize = 128;

const SERVERS: &[u8] = b"servers";
const NAME: &[u8] = b"name";
const ADDRESS: &[u8] = b"ip";
const ICON: &[u8] = b"icon";
const HIDDEN: &[u8] = b"hidden";
const ACCEPT_PACKS: &[u8] = b"acceptTextures";

pub(crate) struct ServerList {
    file: Vec<u8>,
    rows: Vec<Vec<u8>>,
}

impl ServerList {
    pub(crate) async fn read(root: &Path) -> Result<Self, MultiplayerError> {
        let path = root.join(FILE);
        let file = fs::read_limited(&path, MAX_SIZE)
            .await
            .map_err(MultiplayerError::io(&path))?
            .unwrap_or_else(|| nbt::write_root(&[]));
        let rows = rows(&file).map_err(MultiplayerError::UnreadableList)?;
        Ok(Self { file, rows })
    }

    pub(crate) async fn write(&self, root: &Path) -> Result<(), MultiplayerError> {
        let path = root.join(FILE);
        let bytes = self.encode().map_err(MultiplayerError::UnreadableList)?;
        fs::write_atomic(&path, &bytes)
            .await
            .map_err(MultiplayerError::io(&path))
    }

    pub(crate) fn servers(&self) -> Vec<SavedServer> {
        let mut seen = HashSet::new();
        self.rows
            .iter()
            .filter_map(|row| visible(row))
            .filter(|server| seen.insert(server.address.clone()))
            .collect()
    }

    pub(crate) fn add(&mut self, server: &NewServer) -> Result<(), MultiplayerError> {
        let server = validated(server)?;
        if self.position(&server.address).is_some() {
            return Err(MultiplayerError::AlreadySaved(server.address));
        }
        self.rows.retain(|row| {
            !fields(row)
                .is_some_and(|fields| text(&fields, ADDRESS).as_ref() == Some(&server.address))
        });
        self.rows.push(encode(&[], &server)?);
        Ok(())
    }

    pub(crate) fn update(
        &mut self,
        address: &str,
        server: &NewServer,
    ) -> Result<(), MultiplayerError> {
        let server = validated(server)?;
        let index = self
            .position(address)
            .ok_or_else(|| MultiplayerError::NotFound(address.to_owned()))?;
        let moved = server.address != address;
        if moved && self.position(&server.address).is_some() {
            return Err(MultiplayerError::AlreadySaved(server.address));
        }
        let kept: Vec<Field<'_>> = fields(&self.rows[index])
            .unwrap_or_default()
            .into_iter()
            .filter(|field| !moved || field.name != ICON)
            .collect();
        self.rows[index] = encode(&kept, &server)?;
        Ok(())
    }

    pub(crate) fn remove(&mut self, address: &str) -> Result<(), MultiplayerError> {
        let before = self.rows.len();
        self.rows
            .retain(|row| visible(row).is_none_or(|server| server.address != address));
        if self.rows.len() == before {
            Err(MultiplayerError::NotFound(address.to_owned()))
        } else {
            Ok(())
        }
    }

    fn position(&self, address: &str) -> Option<usize> {
        self.rows
            .iter()
            .position(|row| visible(row).is_some_and(|server| server.address == address))
    }

    fn encode(&self) -> io::Result<Vec<u8>> {
        let mut fields = nbt::root(&self.file)?;
        let payload = nbt::write_list(&self.rows)?;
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

fn rows(file: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    let fields = nbt::root(file)?;
    let Some(servers) = fields
        .iter()
        .find(|field| field.name == SERVERS && field.tag == nbt::LIST)
    else {
        return Ok(Vec::new());
    };
    Ok(nbt::list(servers.payload)?
        .into_iter()
        .map(<[u8]>::to_vec)
        .collect())
}

fn fields(row: &[u8]) -> Option<Vec<Field<'_>>> {
    nbt::compound(row).ok()
}

fn find<'a, 'b>(fields: &'b [Field<'a>], name: &[u8]) -> Option<&'b Field<'a>> {
    fields.iter().find(|field| field.name == name)
}

fn text(fields: &[Field<'_>], name: &[u8]) -> Option<String> {
    find(fields, name)?.text()
}

fn visible(row: &[u8]) -> Option<SavedServer> {
    let fields = fields(row)?;
    if find(&fields, HIDDEN).is_some_and(Field::flag) {
        return None;
    }
    Some(SavedServer {
        address: text(&fields, ADDRESS)?,
        name: text(&fields, NAME).unwrap_or_default(),
        icon: text(&fields, ICON).and_then(|icon| icon_url(&icon)),
        resource_packs: match find(&fields, ACCEPT_PACKS) {
            None => ResourcePackPolicy::Prompt,
            Some(field) if field.flag() => ResourcePackPolicy::Enabled,
            Some(_) => ResourcePackPolicy::Disabled,
        },
        last_joined: None,
    })
}

fn icon_url(icon: &str) -> Option<String> {
    let icon: String = icon.split_whitespace().collect();
    let valid = !icon.is_empty()
        && icon
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte));
    valid.then(|| format!("data:image/png;base64,{icon}"))
}

fn validated(server: &NewServer) -> Result<NewServer, MultiplayerError> {
    let name = server.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(MultiplayerError::InvalidName(server.name.clone()));
    }
    let address = server.address.trim();
    ServerAddress::parse(address)?;
    Ok(NewServer {
        name: name.to_owned(),
        address: address.to_owned(),
        resource_packs: server.resource_packs,
    })
}

fn encode(kept: &[Field<'_>], server: &NewServer) -> Result<Vec<u8>, MultiplayerError> {
    let name = nbt::string(&server.name)
        .map_err(|_| MultiplayerError::InvalidName(server.name.clone()))?;
    let address = nbt::string(&server.address)
        .map_err(|_| MultiplayerError::InvalidAddress(server.address.clone()))?;
    let mut fields: Vec<Field<'_>> = kept
        .iter()
        .filter(|field| ![NAME, ADDRESS, HIDDEN, ACCEPT_PACKS].contains(&field.name))
        .copied()
        .collect();
    fields.push(Field {
        name: NAME,
        tag: nbt::STRING,
        payload: &name,
    });
    fields.push(Field {
        name: ADDRESS,
        tag: nbt::STRING,
        payload: &address,
    });
    if server.resource_packs != ResourcePackPolicy::Prompt {
        fields.push(Field {
            name: ACCEPT_PACKS,
            tag: nbt::BYTE,
            payload: if server.resource_packs == ResourcePackPolicy::Enabled {
                &[1]
            } else {
                &[0]
            },
        });
    }
    Ok(nbt::write_compound(&fields))
}
