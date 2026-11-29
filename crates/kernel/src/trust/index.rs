use std::collections::HashSet;

use common::raster::MAX_BYTES as ICON_MAX;
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};

use super::error::TrustError;
use super::hplugin::ARCHIVE_MAX;
use super::signature::Signer;
use crate::manifest::{is_plain, NAME_MAX, SUMMARY_MAX};
use crate::readme::MAX_BYTES as README_MAX;

/// Longest an index may live from when it is fetched, so a stolen repository key cannot
/// publish one that outlasts the key's rotation.
pub const LIFETIME_DAYS: u64 = 30;

/// The signature's trusted comment repeats the subject `hestia-index <repository> <sequence>
/// <expires>`, so a signature cannot be lifted onto another repository, an older sequence or
/// a longer life.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Index {
    pub repository: String,
    /// The minisign public key the index is signed with. Naming it proves nothing on its own: a
    /// key is trusted only once pinned, from the link a publisher shares or on first use.
    pub key: String,
    /// One below what was seen is a replay.
    pub sequence: u64,
    /// Unix seconds; an index past it is refused.
    pub expires: u64,
    /// Besides the index's own host.
    #[serde(default)]
    pub hosts: Vec<String>,
    #[serde(default)]
    pub plugins: Vec<Listing>,
    #[serde(default)]
    pub revoked: Vec<Revocation>,
}

/// `author` is the author's own key; the repository only names it.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub id: String,
    pub author: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub icon: Option<ListingFile>,
    /// The newest release's `README.md`.
    #[serde(default)]
    pub readme: Option<ListingFile>,
    pub releases: Vec<Release>,
}

/// A file served beside the packages, held to its size and digest.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct ListingFile {
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Revocation {
    pub id: String,
    pub version: String,
    #[serde(default)]
    pub reason: String,
}

fn semver(version: &str) -> Option<Version> {
    Version::parse(version).ok()
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_plain_https(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .is_some_and(|authority| {
            !authority.contains('@') && !authority.split(':').next().unwrap_or_default().is_empty()
        })
}

fn well_formed(index: &Index) -> Result<(), String> {
    let mut ids = HashSet::new();
    for listing in &index.plugins {
        if !crate::id::is_plugin(&listing.id) || !ids.insert(&listing.id) {
            return Err(format!("'{}' is not a valid plugin", listing.id));
        }
        if Signer::parse(&listing.author).is_err() {
            return Err(format!("the author key of '{}' is not valid", listing.id));
        }
        let plain = |text: &str, max| text.is_empty() || is_plain(text, max);
        if !plain(&listing.name, NAME_MAX) || !plain(&listing.summary, SUMMARY_MAX) {
            return Err(format!(
                "the name or summary of '{}' is not valid",
                listing.id
            ));
        }
        let file_ok = |file: &ListingFile, max: u64| {
            is_plain_https(&file.url) && is_sha256(&file.sha256) && (1..=max).contains(&file.size)
        };
        if listing
            .icon
            .as_ref()
            .is_some_and(|icon| !file_ok(icon, ICON_MAX))
        {
            return Err(format!("the icon of '{}' is not valid", listing.id));
        }
        if listing
            .readme
            .as_ref()
            .is_some_and(|readme| !file_ok(readme, README_MAX))
        {
            return Err(format!("the readme of '{}' is not valid", listing.id));
        }
        let mut versions = HashSet::new();
        for release in &listing.releases {
            let fine = semver(&release.version).is_some()
                && versions.insert(&release.version)
                && is_sha256(&release.sha256)
                && (1..=ARCHIVE_MAX).contains(&release.size);
            if !fine {
                return Err(format!(
                    "'{}' {} is not a valid release",
                    listing.id, release.version
                ));
            }
        }
    }
    Ok(())
}

impl Index {
    /// Refuses a sequence below `floor`, an index expired at `now` or living past
    /// [`LIFETIME_DAYS`].
    pub fn verify(
        body: &[u8],
        signature: &str,
        signer: &Signer,
        repository: &str,
        floor: u64,
        now: u64,
    ) -> Result<Index, TrustError> {
        let index = Self::signed(body, signature, signer, repository, floor)?;
        if index.expires <= now {
            return Err(TrustError::Expired);
        }
        if index.expires - now > LIFETIME_DAYS * 24 * 3600 {
            return Err(TrustError::Lifetime(LIFETIME_DAYS));
        }
        well_formed(&index).map_err(TrustError::Malformed)?;
        Ok(index)
    }

    /// An index of a repository not yet pinned, verified under `given` (the key the link
    /// carried) or else under the key it names, which the caller must have the user confirm.
    /// Its own id is the repository's.
    pub fn verify_first(
        body: &[u8],
        signature: &str,
        given: Option<&Signer>,
        now: u64,
    ) -> Result<(Index, Signer), TrustError> {
        let claimed = Self::claimed(body)?;
        let signer = match given {
            Some(given) => given.clone(),
            None => Signer::parse(&claimed.key)?,
        };
        let index = Self::verify(body, signature, &signer, &claimed.repository, 0, now)?;
        if !crate::id::is_valid(&index.repository) {
            return Err(TrustError::Malformed(format!(
                "'{}' is not a valid repository id",
                index.repository
            )));
        }
        Ok((index, signer))
    }

    /// What the body says, before anything verifies it.
    fn claimed(body: &[u8]) -> Result<Index, TrustError> {
        serde_json::from_slice(body).map_err(|error| TrustError::Malformed(error.to_string()))
    }

    /// A copy kept from an earlier fetch: expiry is not checked and the sequence must be
    /// exactly `floor`. For display only, never to authorise anything.
    pub fn verify_stored(
        body: &[u8],
        signature: &str,
        signer: &Signer,
        repository: &str,
        floor: u64,
    ) -> Result<Index, TrustError> {
        let index = Self::signed(body, signature, signer, repository, floor)?;
        if index.sequence != floor {
            return Err(TrustError::Sequence {
                got: index.sequence,
                seen: floor,
            });
        }
        well_formed(&index).map_err(TrustError::Malformed)?;
        Ok(index)
    }

    fn signed(
        body: &[u8],
        signature: &str,
        signer: &Signer,
        repository: &str,
        floor: u64,
    ) -> Result<Index, TrustError> {
        let comment = signer.verify(body, signature)?;
        let index = Self::claimed(body)?;
        let subject = format!(
            "hestia-index {} {} {}",
            index.repository, index.sequence, index.expires
        );
        if comment != subject || index.repository != repository {
            return Err(TrustError::Subject);
        }
        if !Signer::parse(&index.key).is_ok_and(|named| named.same_key(signer)) {
            return Err(TrustError::IndexKey);
        }
        if index.sequence < floor {
            return Err(TrustError::Replay {
                got: index.sequence,
                seen: floor,
            });
        }
        Ok(index)
    }

    pub fn revocation(&self, id: &str, version: &str) -> Option<&Revocation> {
        self.revoked
            .iter()
            .find(|revoked| revoked.id == id && revoked.version == version)
    }

    pub fn listing(&self, id: &str) -> Option<&Listing> {
        self.plugins.iter().find(|listing| listing.id == id)
    }

    /// `None` when the index revokes it.
    pub fn release(&self, id: &str, version: &str) -> Option<(&Listing, &Release)> {
        let listing = self.listing(id)?;
        listing
            .releases
            .iter()
            .find(|release| release.version == version)
            .filter(|_| self.revocation(id, version).is_none())
            .map(|release| (listing, release))
    }

    /// Never a revoked release.
    pub fn matching(&self, id: &str, range: &VersionReq) -> Option<(&Listing, &Release)> {
        let listing = self.listing(id)?;
        listing
            .releases
            .iter()
            .filter(|release| self.revocation(id, &release.version).is_none())
            .filter(|release| semver(&release.version).is_some_and(|v| range.matches(&v)))
            .max_by_key(|release| semver(&release.version))
            .map(|release| (listing, release))
    }

    /// Never a revoked release.
    pub fn latest(&self, id: &str) -> Option<(&Listing, &Release)> {
        let listing = self.listing(id)?;
        listing
            .releases
            .iter()
            .filter(|release| self.revocation(id, &release.version).is_none())
            .max_by_key(|release| semver(&release.version))
            .map(|release| (listing, release))
    }
}

#[cfg(feature = "sandbox")]
/// An installed version that is not semver, as a dev install may have, is always older.
pub fn is_newer(candidate: &str, installed: &str) -> bool {
    match (semver(candidate), semver(installed)) {
        (Some(candidate), Some(installed)) => candidate > installed,
        (Some(_), None) => true,
        _ => false,
    }
}

#[cfg(feature = "sandbox")]
/// A version that is not semver, as a dev install may have, is accepted by none.
pub fn accepts(range: &str, version: &str) -> bool {
    match (VersionReq::parse(range), semver(version)) {
        (Ok(range), Some(version)) => range.matches(&version),
        _ => false,
    }
}
