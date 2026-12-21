use std::time::Duration;

use hickory_resolver::proto::rr::RData;
use hickory_resolver::{ResolverBuilder, TokioResolver};

use super::ServerAddress;

const TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) async fn resolve(address: &ServerAddress) -> ServerAddress {
    if !address.may_redirect() {
        return address.clone();
    }
    match tokio::time::timeout(TIMEOUT, redirect(&address.host)).await {
        Ok(Some(redirected)) => {
            tracing::debug!(host = %address.host, target = %redirected.host, "server redirected");
            redirected
        }
        Ok(None) => address.clone(),
        Err(_) => {
            tracing::warn!(host = %address.host, "server redirect lookup timed out");
            address.clone()
        }
    }
}

async fn redirect(host: &str) -> Option<ServerAddress> {
    let resolver = TokioResolver::builder_tokio()
        .and_then(ResolverBuilder::build)
        .inspect_err(|error| tracing::warn!(%error, "system resolver unavailable"))
        .ok()?;
    let lookup = resolver
        .srv_lookup(format!("_minecraft._tcp.{host}."))
        .await
        .inspect_err(|error| tracing::debug!(%error, host, "no server redirect"))
        .ok()?;
    lookup
        .answers()
        .iter()
        .find_map(|record| match &record.data {
            RData::SRV(target) => Some(ServerAddress::new(&target.target.to_string(), target.port)),
            _ => None,
        })
}
