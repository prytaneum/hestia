use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Url;
use sha2::{Digest, Sha256};

use super::error::TrustError;
use super::index::{Index, Release};
use super::link::Link;
use super::repositories::Repository;
use super::signature::Signer;
use crate::vetting::{self, Failure, Hosts, Limits, Policy};

pub(super) const INDEX_MAX: u64 = 4 << 20;
pub(super) const SIGNATURE_MAX: u64 = 4 << 10;
const SIGNATURE_SUFFIX: &str = ".minisig";
const INDEX_TIME: Duration = Duration::from_secs(20);
const ARCHIVE_TIME: Duration = Duration::from_secs(120);

pub(crate) type PolicyFor = fn(&Url, &[String], bool) -> Result<Policy, TrustError>;

fn limits(time: Duration, bytes: u64) -> Limits {
    Limits {
        time: Some(time),
        bytes,
    }
}

pub(crate) fn policy(url: &Url, extra: &[String], unhashed: bool) -> Result<Policy, TrustError> {
    let host = url
        .host_str()
        .ok_or_else(|| TrustError::Fetch("the repository URL has no host".into()))?;
    let mut connect = vec![host];
    connect.extend(extra.iter().map(String::as_str));
    let served: &[&str] = if unhashed { &connect[..1] } else { &[] };
    Ok(Policy::new(Hosts::new(&connect, served)?))
}

#[cfg(feature = "loopback")]
pub(crate) fn loopback(_: &Url, _: &[String], unhashed: bool) -> Result<Policy, TrustError> {
    Ok(Policy::new(
        Hosts::new::<&str>(&[], &[])?.with_loopback(unhashed),
    ))
}

async fn get(
    policy: &Policy,
    url: &str,
    unhashed: bool,
    limits: Limits,
) -> Result<Vec<u8>, TrustError> {
    let fail = |failure: Failure<reqwest::Error>| match failure {
        Failure::Refused(refusal) => TrustError::Fetch(format!("{url}: {refusal}")),
        Failure::Send(error) => TrustError::Fetch(format!("{url}: {error}")),
    };
    let response = policy
        .get(url, unhashed, limits, |request| request.send())
        .await
        .map_err(fail)?;
    if !response.status().is_success() {
        return Err(TrustError::Fetch(format!("{url}: {}", response.status())));
    }
    vetting::read(response, limits).await.map_err(fail)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub struct Fetched {
    pub index: Index,
    packages: Policy,
    body: Vec<u8>,
    signature: String,
}

struct Signed {
    url: Url,
    body: Vec<u8>,
    signature: String,
}

/// The signature is read from the index URL with `.minisig` added.
async fn signed(url: &str, policy_for: PolicyFor) -> Result<Signed, TrustError> {
    let url =
        Url::parse(url).map_err(|_| TrustError::Fetch("the repository URL is not valid".into()))?;
    let policy = policy_for(&url, &[], true)?;
    let body = get(&policy, url.as_str(), true, limits(INDEX_TIME, INDEX_MAX)).await?;
    let signature = get(
        &policy,
        &format!("{url}{SIGNATURE_SUFFIX}"),
        true,
        limits(INDEX_TIME, SIGNATURE_MAX),
    )
    .await?;
    let signature = String::from_utf8(signature).map_err(|_| TrustError::BadSignature)?;
    Ok(Signed {
        url,
        body,
        signature,
    })
}

/// Held to the size and digest the signed index lists.
async fn digested(
    policy: &Policy,
    url: &str,
    size: u64,
    sha256: &str,
    time: Duration,
) -> Result<Vec<u8>, TrustError> {
    let bytes = get(policy, url, false, limits(time, size)).await?;
    match hex::encode(Sha256::digest(&bytes)).eq_ignore_ascii_case(sha256) {
        true => Ok(bytes),
        false => Err(TrustError::Digest(url.to_owned())),
    }
}

/// A file a listing names, such as its readme, fetched under the repository's policy.
pub(crate) async fn listed_file(
    policy: &Policy,
    url: &str,
    size: u64,
    sha256: &str,
) -> Result<Vec<u8>, TrustError> {
    digested(policy, url, size, sha256, INDEX_TIME).await
}

impl Fetched {
    pub async fn index(
        repository: &Repository,
        signer: &Signer,
        policy_for: PolicyFor,
    ) -> Result<Fetched, TrustError> {
        let signed = signed(&repository.url, policy_for).await?;
        let index = Index::verify(
            &signed.body,
            &signed.signature,
            signer,
            &repository.id,
            repository.sequence,
            now(),
        )?;
        Fetched::from(signed, index, policy_for)
    }

    /// The index of a repository not yet added; see [`Index::verify_first`].
    pub async fn first(
        link: &Link,
        policy_for: PolicyFor,
    ) -> Result<(Fetched, Signer), TrustError> {
        let signed = signed(&link.url, policy_for).await?;
        let (index, signer) =
            Index::verify_first(&signed.body, &signed.signature, link.key.as_ref(), now())?;
        Ok((Fetched::from(signed, index, policy_for)?, signer))
    }

    fn from(signed: Signed, index: Index, policy_for: PolicyFor) -> Result<Fetched, TrustError> {
        let packages = policy_for(&signed.url, &index.hosts, false)?;
        Ok(Fetched {
            index,
            packages,
            body: signed.body,
            signature: signed.signature,
        })
    }

    pub(crate) fn signed_copy(&self) -> (&[u8], &str) {
        (&self.body, &self.signature)
    }

    pub async fn archive(&self, release: &Release) -> Result<Vec<u8>, TrustError> {
        digested(
            &self.packages,
            &release.url,
            release.size,
            &release.sha256,
            ARCHIVE_TIME,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_reaches_its_own_host_and_the_hosts_its_index_names_and_nothing_else() {
        let url = Url::parse("https://repo.example/index.json").unwrap();
        let reach = |policy: &Policy, url: &str, unhashed| {
            policy.vet(&Url::parse(url).unwrap(), unhashed).is_ok()
        };

        let index = policy(&url, &[], true).unwrap();
        assert!(reach(&index, "https://repo.example/index.json", true));
        assert!(!reach(&index, "https://cdn.example/a", true));
        assert!(!reach(&index, "http://repo.example/index.json", true));

        let packages = policy(&url, &["cdn.example".into()], false).unwrap();
        assert!(reach(&packages, "https://cdn.example/a.hplugin", false));
        assert!(reach(&packages, "https://repo.example/a.hplugin", false));
        assert!(
            !reach(&packages, "https://cdn.example/a.hplugin", true),
            "a package is always held to a digest"
        );
        assert!(!reach(&packages, "https://other.example/a.hplugin", false));
    }
}
