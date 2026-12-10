//! Claiming the ports servers listen on.

use std::collections::HashSet;

use anyhow::{Context, Result};

const SPAN: u16 = 100;

/// What must be free on a port: TCP, UDP, or both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    Udp,
    TcpAndUdp,
}

/// Whether the host would let `port` be bound for `transport` right now.
pub type PortProbe = fn(u16, Transport) -> bool;

pub(super) fn can_bind(port: u16, transport: Transport) -> bool {
    match transport {
        Transport::Tcp => std::net::TcpListener::bind(("0.0.0.0", port)).is_ok(),
        Transport::Udp => std::net::UdpSocket::bind(("0.0.0.0", port)).is_ok(),
        Transport::TcpAndUdp => can_bind(port, Transport::Tcp) && can_bind(port, Transport::Udp),
    }
}

pub(crate) struct Ports {
    claimed: HashSet<u16>,
    probe: PortProbe,
}

impl Ports {
    pub(super) fn new(claimed: HashSet<u16>, probe: PortProbe) -> Self {
        Ports { claimed, probe }
    }

    pub(crate) fn unavailable(&self, port: u16, transport: Transport) -> bool {
        self.claimed.contains(&port) || !(self.probe)(port, transport)
    }

    pub(crate) fn allocate(&self, base: u16, transport: Transport) -> Result<u16> {
        (base..base.saturating_add(SPAN))
            .find(|port| !self.unavailable(*port, transport))
            .with_context(|| format!("no free port in {base}..{}", base.saturating_add(SPAN)))
    }

    pub(crate) fn claim(&mut self, port: u16) {
        self.claimed.insert(port);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bedrock_game_port_needs_tcp_and_udp_free() {
        let tcp = std::net::TcpListener::bind(("0.0.0.0", 0)).unwrap();
        let port = tcp.local_addr().unwrap().port();
        let mut ports = Ports::new(HashSet::new(), can_bind);
        assert!(ports.unavailable(port, Transport::TcpAndUdp));
        ports.claim(port.wrapping_add(1));
        assert!(ports.unavailable(port.wrapping_add(1), Transport::Udp));
    }
}
