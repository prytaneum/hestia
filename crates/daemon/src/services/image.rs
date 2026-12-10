//! Remote images, fetched on the webview's behalf.

use proto::daemon::{ImageFetch, ImageFetchParams};
use proto::error::{ErrorInfo, Field};

use crate::runtime::Channels;

enum Mode<'a> {
    Open {
        url: &'a str,
        source: &'a str,
    },
    Listing {
        repository: &'a str,
        plugin: &'a str,
    },
    Url {
        plugin: &'a str,
        url: &'a str,
    },
    Asset {
        plugin: &'a str,
        digest: &'a str,
        path: &'a str,
    },
}

fn only(p: &ImageFetchParams, allowed: &[Field]) -> Result<(), ErrorInfo> {
    let given = [
        (Field::Url, &p.url),
        (Field::Source, &p.source),
        (Field::Repository, &p.repository),
        (Field::Plugin, &p.plugin),
        (Field::Asset, &p.asset),
        (Field::Digest, &p.digest),
    ]
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .map(|(field, _)| field)
    .collect::<Vec<_>>();
    match given.iter().all(|field| allowed.contains(field)) {
        true => Ok(()),
        false => Err(ErrorInfo::MutuallyExclusive { options: given }),
    }
}

fn mode(p: &ImageFetchParams) -> Result<Mode<'_>, ErrorInfo> {
    if !p.repository.is_empty() {
        only(p, &[Field::Repository, Field::Plugin])?;
        if p.plugin.is_empty() {
            return Err(ErrorInfo::FieldRequired {
                field: Field::Plugin,
            });
        }
        return Ok(Mode::Listing {
            repository: &p.repository,
            plugin: &p.plugin,
        });
    }
    if !p.plugin.is_empty() {
        return match (p.url.is_empty(), p.asset.is_empty()) {
            (false, true) => {
                only(p, &[Field::Plugin, Field::Url])?;
                Ok(Mode::Url {
                    plugin: &p.plugin,
                    url: &p.url,
                })
            }
            (true, false) => {
                only(p, &[Field::Plugin, Field::Asset, Field::Digest])?;
                if p.digest.is_empty() {
                    return Err(ErrorInfo::FieldRequired {
                        field: Field::Digest,
                    });
                }
                Ok(Mode::Asset {
                    plugin: &p.plugin,
                    digest: &p.digest,
                    path: &p.asset,
                })
            }
            (true, true) => Err(ErrorInfo::FieldRequired { field: Field::Url }),
            (false, false) => Err(ErrorInfo::MutuallyExclusive {
                options: vec![Field::Url, Field::Asset],
            }),
        };
    }
    if !p.asset.is_empty() {
        return Err(ErrorInfo::FieldRequired {
            field: Field::Plugin,
        });
    }
    only(p, &[Field::Url, Field::Source])?;
    match p.url.is_empty() {
        true => Err(ErrorInfo::FieldRequired { field: Field::Url }),
        false => Ok(Mode::Open {
            url: &p.url,
            source: &p.source,
        }),
    }
}

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ImageFetch, _, _>(|p: ImageFetchParams, ctx| async move {
        let (plugins, engine) = (ctx.runtime.plugins(), ctx.runtime.engine());
        let fetched = match mode(&p)? {
            Mode::Open { url, source } => engine.fetch_image(url, source).await,
            Mode::Listing { repository, plugin } => {
                let icon = plugins
                    .listing_icon(repository, plugin)
                    .await
                    .map_err(ErrorInfo::from)?;
                engine.fetch_listed_image(&icon).await
            }
            Mode::Url { plugin, url } => {
                let granted = plugins.ui_grant(plugin).await.map_err(ErrorInfo::from)?;
                engine.fetch_granted_image(url, &granted.policy).await
            }
            Mode::Asset {
                plugin,
                digest,
                path,
            } => {
                let bytes = plugins
                    .ui_asset(plugin, digest, path)
                    .await
                    .map_err(ErrorInfo::from)?;
                engine.packaged_image(bytes)
            }
        };
        fetched.map_err(crate::runtime::engine_error)
    });
}
