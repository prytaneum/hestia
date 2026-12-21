use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Fingerprint;
use crate::protocol::ParseError;

const PREFIX: &str = "HST1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinToken {
    pub ca: Fingerprint,
    pub secret: String,
}

impl fmt::Display for JoinToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{PREFIX}-{}-{}", self.ca, self.secret)
    }
}

impl FromStr for JoinToken {
    type Err = ParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut parts = value.trim().splitn(3, '-');
        let (Some(PREFIX), Some(ca), Some(secret)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(ParseError::JoinToken);
        };
        if secret.is_empty() {
            return Err(ParseError::JoinToken);
        }
        Ok(Self {
            ca: ca.parse().map_err(|_| ParseError::JoinToken)?,
            secret: secret.to_owned(),
        })
    }
}

impl Serialize for JoinToken {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for JoinToken {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}
