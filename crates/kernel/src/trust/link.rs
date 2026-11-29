use super::error::TrustError;
use super::signature::Signer;

const KEY: &str = "key=";

/// A repository as a publisher shares it: the index URL, and the key in the fragment, which a
/// browser never sends to the host.
#[derive(Debug, Clone)]
pub struct Link {
    pub url: String,
    pub key: Option<Signer>,
}

impl Link {
    pub fn parse(text: &str) -> Result<Link, TrustError> {
        let text = text.trim();
        let (url, fragment) = text.split_once('#').unwrap_or((text, ""));
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return Err(TrustError::Link("it is not a URL".into()));
        }
        let key = match fragment {
            "" => None,
            _ => {
                let encoded = fragment
                    .strip_prefix(KEY)
                    .ok_or_else(|| TrustError::Link("its fragment is not #key=<key>".into()))?;
                Some(Signer::parse(&percent_decoded(encoded)?)?)
            }
        };
        Ok(Link {
            url: url.to_owned(),
            key,
        })
    }

    /// What a publisher shares for a repository signed with `key`.
    pub fn share(url: &str, key: &Signer) -> String {
        format!("{url}#{KEY}{}", key.key())
    }
}

// A chat client or browser may have escaped the key's `+`, `/` or `=`.
fn percent_decoded(text: &str) -> Result<String, TrustError> {
    let malformed = || TrustError::Link("its key is not escaped correctly".into());
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        if byte == b'%' {
            let hex = tail.get(..2).ok_or_else(malformed)?;
            let hex = std::str::from_utf8(hex).map_err(|_| malformed())?;
            bytes.push(u8::from_str_radix(hex, 16).map_err(|_| malformed())?);
            rest = &tail[2..];
        } else {
            bytes.push(byte);
            rest = tail;
        }
    }
    String::from_utf8(bytes).map_err(|_| malformed())
}
