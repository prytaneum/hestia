use std::net::IpAddr;

#[cfg(feature = "sandbox")]
use super::Refusal;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HostError {
    #[error("`{0}` is not a host name")]
    Malformed(String),
    #[error("`{0}` is an IP address; grant a host name")]
    IpLiteral(String),
    #[error("`{0}` would match every name under a public suffix")]
    PublicSuffix(String),
}

#[derive(Debug, Clone)]
enum Allowed {
    Any,
    Only(Vec<String>),
}

impl Allowed {
    fn matches(&self, host: &str) -> bool {
        match self {
            Allowed::Any => true,
            Allowed::Only(entries) => entries.iter().any(|entry| matches(entry, host)),
        }
    }
}

/// An entry is an exact name or `*.domain`, which matches names exactly one label below
/// `domain`.
#[derive(Debug, Clone)]
pub struct Hosts {
    connect: Allowed,
    #[cfg(feature = "sandbox")]
    unhashed: Allowed,
    // Granted only by a test policy; `Some(true)` also lets its files carry no checksum.
    #[cfg(feature = "sandbox")]
    loopback: Option<bool>,
}

impl Hosts {
    /// Refuses an IP address and a wildcard over a public suffix (`*.com`, `*.github.io`).
    pub fn new<S: AsRef<str>>(connect: &[S], unhashed: &[S]) -> Result<Self, HostError> {
        let entries = |list: &[S]| {
            list.iter()
                .map(|e| entry(e.as_ref()))
                .collect::<Result<Vec<_>, _>>()
        };
        #[cfg(not(feature = "sandbox"))]
        entries(unhashed)?;
        Ok(Hosts {
            connect: Allowed::Only(entries(connect)?),
            #[cfg(feature = "sandbox")]
            unhashed: Allowed::Only(entries(unhashed)?),
            #[cfg(feature = "sandbox")]
            loopback: None,
        })
    }

    /// Reaches nothing.
    pub fn none() -> Self {
        Hosts {
            connect: Allowed::Only(Vec::new()),
            #[cfg(feature = "sandbox")]
            unhashed: Allowed::Only(Vec::new()),
            #[cfg(feature = "sandbox")]
            loopback: None,
        }
    }

    /// A body must still carry a checksum.
    pub fn open() -> Self {
        Hosts {
            connect: Allowed::Any,
            #[cfg(feature = "sandbox")]
            unhashed: Allowed::Only(Vec::new()),
            #[cfg(feature = "sandbox")]
            loopback: None,
        }
    }

    pub fn open_unhashed() -> Self {
        Hosts {
            connect: Allowed::Any,
            #[cfg(feature = "sandbox")]
            unhashed: Allowed::Any,
            #[cfg(feature = "sandbox")]
            loopback: None,
        }
    }

    /// Nothing else reaches loopback, and only a test build has this.
    #[cfg(all(feature = "sandbox", any(test, feature = "loopback")))]
    pub fn with_loopback(self, unhashed: bool) -> Self {
        Hosts {
            loopback: Some(unhashed),
            ..self
        }
    }

    #[cfg(feature = "sandbox")]
    pub(super) fn lists_hosts(&self) -> bool {
        matches!(self.connect, Allowed::Only(_))
    }

    /// `host` must be lowercase and without a trailing dot.
    pub fn reaches(&self, host: &str) -> bool {
        self.connect.matches(host)
    }

    #[cfg(feature = "sandbox")]
    pub(super) fn serves_unhashed(&self, host: &str) -> bool {
        self.unhashed.matches(host)
    }

    #[cfg(feature = "sandbox")]
    pub(super) fn vet_loopback(&self, host: String, unhashed: bool) -> Result<(), Refusal> {
        match self.loopback {
            None => Err(Refusal::NotHttps),
            Some(false) if unhashed => Err(Refusal::Unhashed(host)),
            Some(_) => Ok(()),
        }
    }
}

fn matches(entry: &str, host: &str) -> bool {
    match entry.strip_prefix("*.") {
        Some(domain) => host
            .strip_suffix(domain)
            .and_then(|rest| rest.strip_suffix('.'))
            .is_some_and(|label| !label.is_empty() && !label.contains('.')),
        None => host == entry,
    }
}

fn entry(raw: &str) -> Result<String, HostError> {
    let host = raw.trim_end_matches('.').to_ascii_lowercase();
    if host.trim_matches(['[', ']']).parse::<IpAddr>().is_ok() {
        return Err(HostError::IpLiteral(raw.to_string()));
    }
    let (wildcard, name) = match host.strip_prefix("*.") {
        Some(name) => (true, name),
        None => (false, host.as_str()),
    };
    if !is_name(name) {
        return Err(HostError::Malformed(raw.to_string()));
    }
    let is_suffix =
        psl::suffix(name.as_bytes()).is_some_and(|suffix| suffix.as_bytes().len() == name.len());
    if wildcard && is_suffix {
        return Err(HostError::PublicSuffix(raw.to_string()));
    }
    Ok(host)
}

fn is_name(name: &str) -> bool {
    let label = |label: &str| {
        (1..=63).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    name.len() <= 253 && name.contains('.') && name.split('.').all(label)
}
