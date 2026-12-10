use std::path::Path;

use proto::error::ErrorInfo;
use proto::plugin::{
    Choice, PluginAnswer, PluginBadges, PluginDisable, PluginEnable, PluginEntries, PluginGrant,
    PluginIconRead, PluginInspect, PluginInspectRelease, PluginInstall, PluginInstallRelease,
    PluginList, PluginListingReadme, PluginPermission, PluginReadmeRead, PluginRemove,
    PluginRepoAdd, PluginRepoBrowse, PluginRepoInspect, PluginRepoList, PluginRepoRemove,
    PluginRun, PluginSecretSet, PluginUiAsset, PluginUiAssetResult, PluginUiBundle, PluginUiFrame,
    PluginUiFrameResult, PluginUiStateRead, PluginUiStateWrite, PluginUpdateApply,
    PluginUpdateInspect, PluginUpdates,
};
use proto::wire::JobStarted;
use proto::Empty;

use crate::jobs::PluginCommand;
use crate::router::{Caller, Channels, HandlerContext};
use crate::runtime::resolve_scope;

/// A relative path would resolve against the daemon's working directory, which
/// is not the client's.
fn package_dir(path: &str) -> Result<&Path, ErrorInfo> {
    let dir = Path::new(path);
    match dir.is_absolute() {
        true => Ok(dir),
        false => Err(ErrorInfo::MalformedRequest {
            detail: "the package path must be absolute".into(),
        }),
    }
}

/// The detail never carries the tag: it is client input and the router logs a refusal's detail.
pub(super) fn checked_locale(locale: Option<&str>) -> Result<(), ErrorInfo> {
    match locale.filter(|tag| !kernel::is_locale(tag)) {
        Some(_) => Err(ErrorInfo::MalformedRequest {
            detail: "the locale is not a BCP 47 tag".into(),
        }),
        None => Ok(()),
    }
}

fn resolved(ctx: &HandlerContext, mut choice: Choice) -> Result<Choice, ErrorInfo> {
    choice.entries = resolve_scope(ctx.runtime.engine(), choice.entries)?;
    Ok(choice)
}

pub(super) fn register(on: &mut Channels<'_>) {
    on.handle::<PluginList, _, _>(|_: Empty, ctx| async move { Ok(ctx.runtime.plugins().list()) });

    on.handle::<PluginAnswer, _, _>(|p, ctx| async move {
        ctx.runtime
            .surface()
            .answer(&p.request, &p.plugin, p.accepted);
        Ok(Empty {})
    });

    on.handle::<PluginRun, _, _>(|p, ctx| async move {
        let person = matches!(ctx.caller, Caller::Client);
        checked_locale(p.locale.as_deref())?;
        let id = ctx.runtime.start_plugin_command(
            &ctx.jobs(),
            PluginCommand {
                id: p.id,
                plugin: p.plugin,
                command: p.command,
                args: p.args,
                person,
                locale: p.locale,
            },
        )?;
        Ok(JobStarted { id })
    });

    on.handle::<PluginGrant, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .installed_grant(&p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginIconRead, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .installed_icon(&p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginReadmeRead, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .installed_readme(&p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginUiBundle, _, _>(|p, ctx| async move {
        checked_locale(p.locale.as_deref())?;
        ctx.runtime
            .plugins()
            .ui_bundle(&p.plugin, p.locale.as_deref())
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginUiFrame, _, _>(|p, ctx| async move {
        let entry = ctx
            .runtime
            .plugins()
            .ui_entry(&p.plugin, &p.digest)
            .await
            .map_err(ErrorInfo::from)?;
        Ok(PluginUiFrameResult { entry })
    });

    on.handle::<PluginUiAsset, _, _>(|p, ctx| async move {
        let body = ctx
            .runtime
            .plugins()
            .ui_frame_asset(&p.plugin, &p.digest, &p.path)
            .await
            .map_err(ErrorInfo::from)?;
        Ok(PluginUiAssetResult { body })
    });

    on.handle::<PluginEnable, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .enable(&p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginDisable, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .disable(&p.id, p.cascade)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginInspect, _, _>(|p, ctx| async move {
        let dir = package_dir(&p.path)?;
        ctx.runtime
            .plugins()
            .inspect(dir)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginInstall, _, _>(|p, ctx| async move {
        let dir = package_dir(&p.path)?;
        let choice = resolved(&ctx, p.choice)?;
        ctx.runtime
            .plugins()
            .install(dir, &p.approval_digest, choice)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginRepoList, _, _>(|_: Empty, ctx| async move {
        Ok(ctx.runtime.plugins().repositories())
    });

    on.handle::<PluginRepoInspect, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .inspect_repository(&p.link)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginRepoAdd, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .add_repository(&p.link, &p.signer)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginListingReadme, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .listing_readme(&p.repository, &p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginRepoBrowse, _, _>(|_: Empty, ctx| async move {
        let catalogue = ctx
            .runtime
            .plugins()
            .browse()
            .await
            .map_err(ErrorInfo::from)?;
        ctx.runtime.publish_revoked(&catalogue.revoked);
        Ok(catalogue)
    });

    on.handle::<PluginRepoRemove, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .remove_repository(&p.id)
            .await
            .map(|()| Empty {})
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginInspectRelease, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .inspect_release(&p.repository, &p.id, p.version.as_deref())
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginInstallRelease, _, _>(|p, ctx| async move {
        let release = p.release;
        let choice = resolved(&ctx, p.choice)?;
        ctx.runtime
            .plugins()
            .install_release(
                &release.repository,
                &release.id,
                release.version.as_deref(),
                &p.approval_digest,
                choice,
            )
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginUpdates, _, _>(|_: Empty, ctx| async move {
        Ok(ctx.runtime.plugins().check_updates().await)
    });

    on.handle::<PluginUpdateInspect, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .inspect_update(&p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginUpdateApply, _, _>(|p, ctx| async move {
        let scope = p
            .entries
            .map(|scope| resolve_scope(ctx.runtime.engine(), scope))
            .transpose()?;
        ctx.runtime
            .plugins()
            .update(&p.id, &p.approval_digest, scope)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginPermission, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .set_permission(&p.id, &p.permission, p.granted)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginEntries, _, _>(|p, ctx| async move {
        let scope = resolve_scope(ctx.runtime.engine(), p.entries)?;
        ctx.runtime
            .plugins()
            .set_entries(&p.id, scope)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginRemove, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .remove(&p.id)
            .await
            .map(|()| Empty {})
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginBadges, _, _>(|_: Empty, ctx| async move {
        ctx.runtime
            .plugins()
            .badges()
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginUiStateRead, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .ui_state(&p.id)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginUiStateWrite, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .set_ui_state(&p.id, p.paused, p.keep_live)
            .await
            .map_err(ErrorInfo::from)
    });

    on.handle::<PluginSecretSet, _, _>(|p, ctx| async move {
        ctx.runtime
            .plugins()
            .store_secret(&p.id, &p.key, &p.value)
            .await
            .map(|()| Empty {})
            .map_err(ErrorInfo::from)
    });
}
