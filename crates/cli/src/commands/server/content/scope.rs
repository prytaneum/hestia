use api::catalog::{ContentTarget, ListProviders, ProviderInfo};
use api::content::ContentKind;
use api::servers::{GetServer, ListSoftware, Server};
use clap::Args;
use client::{Client, ClientError};

use super::{Kind, label};
use crate::ui::usage_error;

#[derive(Debug, Args)]
pub struct ScopeArgs {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(
        long,
        help = "Kind of content [default: what the server's software loads]"
    )]
    kind: Option<Kind>,
    #[arg(
        long,
        help = "Provider to use, see `hestia content providers` [default: the first one that offers the kind]"
    )]
    provider: Option<String>,
}

pub struct Scope {
    pub server: Server,
    pub kind: ContentKind,
    pub provider: ProviderInfo,
    pub target: ContentTarget,
}

impl ScopeArgs {
    pub async fn resolve(self, client: &Client) -> Result<Scope, ClientError> {
        let route = GetServer {
            server: self.server,
        };
        let server = client.send(&route, &()).await?;
        let software = client.send(&ListSoftware {}, &()).await?;
        let Some(software) = software
            .into_iter()
            .find(|software| software.id == server.software)
        else {
            usage_error(format_args!("the daemon doesn't know {}", server.software));
        };
        let Some(kind) = self
            .kind
            .map(ContentKind::from)
            .or_else(|| software.content.first().copied())
            .filter(|kind| software.content.contains(kind))
        else {
            usage_error(format_args!(
                "{} doesn't load that kind of content",
                software.name
            ));
        };
        let providers = client.send(&ListProviders {}, &()).await?;
        let Some(provider) = providers.into_iter().find(|provider| {
            provider.kinds.contains(&kind)
                && self.provider.as_ref().is_none_or(|id| provider.id == *id)
        }) else {
            usage_error(format_args!(
                "{} offers no {}s, see `hestia content providers`",
                self.provider.as_deref().unwrap_or("the daemon"),
                label(kind)
            ));
        };
        Ok(Scope {
            kind,
            provider,
            target: ContentTarget {
                game_version: Some(server.game_version.clone()),
                loaders: Some(software.loaders),
            },
            server,
        })
    }
}
