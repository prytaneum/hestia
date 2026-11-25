//! Remote images, fetched on the webview's behalf.

use proto::error::{ErrorInfo, Field};
use proto::image::{ImageFetch, ImageFetchParams};

use crate::runtime::Channels;

fn listing(p: &ImageFetchParams) -> Result<Option<(&str, &str)>, ErrorInfo> {
    if p.repository.is_empty() && p.plugin.is_empty() {
        return Ok(None);
    }
    if !p.url.is_empty() || !p.source.is_empty() {
        let given = [
            (Field::Url, &p.url),
            (Field::Source, &p.source),
            (Field::Repository, &p.repository),
            (Field::Plugin, &p.plugin),
        ];
        return Err(ErrorInfo::MutuallyExclusive {
            options: given
                .into_iter()
                .filter(|(_, value)| !value.is_empty())
                .map(|(field, _)| field)
                .collect(),
        });
    }
    match (p.repository.as_str(), p.plugin.as_str()) {
        ("", _) => Err(ErrorInfo::FieldRequired {
            field: Field::Repository,
        }),
        (_, "") => Err(ErrorInfo::FieldRequired {
            field: Field::Plugin,
        }),
        listed => Ok(Some(listed)),
    }
}

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<ImageFetch, _, _>(|p: ImageFetchParams, ctx| async move {
        if let Some((repository, plugin)) = listing(&p)? {
            let icon = ctx
                .runtime
                .plugins()
                .listing_icon(repository, plugin)
                .await
                .map_err(ErrorInfo::from)?;
            return ctx
                .runtime
                .engine()
                .fetch_listed_image(&icon)
                .await
                .map_err(crate::runtime::engine_error);
        }
        if p.url.is_empty() {
            return Err(ErrorInfo::FieldRequired { field: Field::Url });
        }
        ctx.runtime
            .engine()
            .fetch_image(&p.url, &p.source)
            .await
            .map_err(crate::runtime::engine_error)
    });
}
