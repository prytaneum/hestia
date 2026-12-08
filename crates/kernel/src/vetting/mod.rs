#[cfg(feature = "sandbox")]
mod client;
mod hosts;
#[cfg(feature = "sandbox")]
mod policy;
#[cfg(feature = "sandbox")]
mod resolver;

use proto::error::ErrorInfo;

pub use hosts::{HostError, Hosts};
#[cfg(feature = "sandbox")]
pub use policy::{read, Failure, Limits, Policy};
#[cfg(feature = "sandbox")]
pub use resolver::was_refused;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("only https requests are allowed")]
    NotHttps,
    #[error("the request URL is not valid")]
    BadUrl,
    #[error("the request URL carries credentials")]
    Credentials,
    #[error("an IP address cannot be a destination")]
    IpLiteral,
    #[error("`{0}` is not one of the hosts this request may use")]
    HostNotGranted(String),
    #[error("`{0}` is not a host declared as serving unhashed files")]
    Unhashed(String),
    #[error("the answer is larger than {0} bytes")]
    TooLarge(u64),
    #[error("the redirect target is not a valid URL")]
    BadRedirect,
    #[error("too many redirects")]
    TooManyRedirects,
}

#[cfg(feature = "sandbox")]
impl Refusal {
    /// Names the refusal without the host or URL it carries, so a log line can say it.
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Refusal::NotHttps => "not-https",
            Refusal::BadUrl => "bad-url",
            Refusal::Credentials => "credentials",
            Refusal::IpLiteral => "ip-literal",
            Refusal::HostNotGranted(_) => "host-not-granted",
            Refusal::Unhashed(_) => "unhashed",
            Refusal::TooLarge(_) => "too-large",
            Refusal::BadRedirect => "bad-redirect",
            Refusal::TooManyRedirects => "too-many-redirects",
        }
    }
}

impl From<Refusal> for ErrorInfo {
    fn from(refusal: Refusal) -> Self {
        ErrorInfo::DownloadFailed {
            detail: refusal.to_string(),
        }
    }
}
