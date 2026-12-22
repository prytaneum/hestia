use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, TcpListener};

use super::ServerError;

pub type Ports = BTreeMap<String, u16>;

pub(super) struct PortSpec {
    pub name: &'static str,
    pub keys: &'static [&'static str],
    pub default: u16,
}

#[derive(Debug, Clone)]
pub struct PortHolder {
    pub server: String,
    pub name: String,
}

pub(super) fn assign(
    specs: &[PortSpec],
    server: &str,
    mut ports: Ports,
    requested: Ports,
    mut used: HashMap<u16, PortHolder>,
) -> Result<Ports, ServerError> {
    let holder = |name: &str| PortHolder {
        server: server.to_owned(),
        name: name.to_owned(),
    };
    ports.retain(|name, _| !requested.contains_key(name));
    used.extend(ports.iter().map(|(name, port)| (*port, holder(name))));
    for (name, port) in requested {
        if !specs.iter().any(|spec| spec.name == name) {
            return Err(ServerError::UnknownPort {
                name,
                available: specs.iter().map(|spec| spec.name).collect(),
            });
        }
        if let Some(holder) = used.remove(&port) {
            return Err(ServerError::PortTaken { port, holder });
        }
        used.insert(port, holder(&name));
        ports.insert(name, port);
    }
    for spec in specs {
        if ports.contains_key(spec.name) {
            continue;
        }
        let port = (spec.default..=u16::MAX)
            .find(|port| !used.contains_key(port) && is_free(Ipv4Addr::UNSPECIFIED.into(), *port))
            .ok_or(ServerError::PortInUse(spec.default))?;
        used.insert(port, holder(spec.name));
        ports.insert(spec.name.to_owned(), port);
    }
    Ok(ports)
}

pub(super) fn is_free(address: IpAddr, port: u16) -> bool {
    !matches!(
        TcpListener::bind((address, port)),
        Err(error) if error.kind() == ErrorKind::AddrInUse
    )
}
