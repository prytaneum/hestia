//! Third-party content: the source catalogue (search, project, versions) and
//! the per-entry install surface, one channel per verb for servers and
//! instances alike.

use kernel::content::InstallCheck;
use proto::content::{
    ContentAddItem, ContentDone, ContentInspect, ContentKind, ContentListResult, ContentProjectGet,
    ContentResolveUrl, ContentSearch, ContentSources, ContentVersions, EntryContentAddParams,
    EntryContentSetVersionParams, EntryContentUpdateParams, EntryUpdates, InstanceContentAdd,
    InstanceContentAvailableUpdates, InstanceContentCheckUpdates, InstanceContentEnable,
    InstanceContentHold, InstanceContentList, InstanceContentMatches, InstanceContentRemove,
    InstanceContentSetVersion, InstanceContentUpdate, ServerContentAdd,
    ServerContentAvailableUpdates, ServerContentCheckUpdates, ServerContentEnable,
    ServerContentHold, ServerContentList, ServerContentMatches, ServerContentRemove,
    ServerContentSetVersion, ServerContentUpdate,
};
use proto::error::{EntryKind, EntryTarget, ErrorInfo, Field};
use proto::job::{Job, JobStarted};
use proto::minecraft::ProvisionProgress;
use proto::warning::WarningInfo;
use proto::Empty;

use super::guards::{
    entry_for, entry_held, require_content_items, require_item_names, require_one_for_file, Hold,
    Intent,
};
use crate::runtime::{Channels, ContentJob, HandlerContext, JobKind, ServiceResult};

pub(super) fn register(on: &mut Channels<'_>) {
    register_sources(on);
    register_entry(on);
}

fn register_sources(on: &mut Channels<'_>) {
    on.handle::<ContentSources, _, _>(|_: Empty, ctx| async move {
        Ok(ctx.runtime.engine().content().sources())
    });

    on.handle::<ContentSearch, _, _>(|mut q, ctx| async move {
        let engine = ctx.runtime.engine();
        q.loaders = engine.minecraft().declared_loaders(&q.loaders);
        engine
            .content()
            .search(&q)
            .await
            .map_err(crate::runtime::engine_error)
    });

    on.handle::<ContentProjectGet, _, _>(|p, ctx| async move {
        if p.project.is_empty() {
            return Err(ErrorInfo::FieldRequired {
                field: Field::Project,
            });
        }
        ctx.runtime
            .engine()
            .content()
            .project(&p.source, &p.project, p.kind)
            .await
            .map_err(crate::runtime::engine_error)
    });

    on.handle::<ContentResolveUrl, _, _>(|p, ctx| async move {
        if p.url.is_empty() {
            return Err(ErrorInfo::FieldRequired { field: Field::Url });
        }
        ctx.runtime
            .engine()
            .content()
            .resolve_url(&p.url)
            .await
            .map_err(crate::runtime::engine_error)
    });

    on.handle::<ContentVersions, _, _>(|mut q, ctx| async move {
        if q.project.is_empty() {
            return Err(ErrorInfo::FieldRequired {
                field: Field::Project,
            });
        }
        let engine = ctx.runtime.engine();
        q.loaders = engine.minecraft().declared_loaders(&q.loaders);
        let versions = engine
            .content()
            .versions(&q)
            .await
            .map_err(crate::runtime::engine_error)?;
        Ok(versions)
    });

    on.handle::<ContentInspect, _, _>(|p, ctx| async move {
        if p.path.is_empty() {
            return Err(ErrorInfo::FieldRequired { field: Field::Path });
        }
        Ok(ctx.runtime.engine().inspect_content_file(&p.path).await)
    });
}

fn register_entry(on: &mut Channels<'_>) {
    on.handle_for::<ServerContentAdd, _, _>(add::<ServerContentAdd>);
    on.handle_for::<InstanceContentAdd, _, _>(add::<InstanceContentAdd>);

    on.twins::<ServerContentList, InstanceContentList, _, _>(|p, ctx| async move {
        let entry = entry_for(&ctx, &p.target, Intent::Read)?;
        let engine = ctx.runtime.engine();
        let (items, untracked) = engine
            .entry_content(entry.entry_ref(), p.kind)
            .map_err(crate::runtime::engine_error)?;
        Ok(ContentListResult {
            unavailable_sources: engine.content().missing_sources(&items),
            items,
            untracked,
        })
    });

    on.twins::<ServerContentRemove, InstanceContentRemove, _, _>(|p, ctx| async move {
        if p.items.is_empty() {
            return Err(ErrorInfo::FieldRequired { field: Field::Item });
        }
        require_item_names(&p.items)?;
        let (entry, _claim) = entry_held(&ctx, &p.target, Hold::stopped(JobKind::Content))?;
        ctx.runtime
            .engine()
            .remove_entry_content(entry.entry_ref(), p.kind, &p.items, &p.worlds)
            .map_err(crate::runtime::engine_error)?;
        ctx.runtime.plugins().content_changed(entry.kind, &entry.id);
        Ok(Empty {})
    });

    on.handle_for::<ServerContentUpdate, _, _>(update::<ServerContentUpdate>);
    on.handle_for::<InstanceContentUpdate, _, _>(update::<InstanceContentUpdate>);

    on.twins::<ServerContentEnable, InstanceContentEnable, _, _>(|p, ctx| async move {
        if p.item.is_empty() {
            return Err(ErrorInfo::FieldRequired { field: Field::Item });
        }
        let (entry, _claim) = entry_held(&ctx, &p.target, Hold::stopped(JobKind::Content))?;
        match ctx.runtime.engine().enable_entry_content(
            entry.entry_ref(),
            p.kind,
            &p.item,
            p.enabled,
            &p.worlds,
        ) {
            Ok(0) => Err(ErrorInfo::ContentNotFound {
                reference: p.item.clone(),
            }),
            Ok(_) => {
                ctx.runtime.plugins().content_changed(entry.kind, &entry.id);
                Ok(Empty {})
            }
            Err(e) => Err(crate::runtime::engine_error(e)),
        }
    });

    on.twins::<ServerContentCheckUpdates, InstanceContentCheckUpdates, _, _>(|p, ctx| async move {
        let entry = entry_for(&ctx, &p.target, Intent::Read)?;
        let checked = ctx
            .runtime
            .engine()
            .check_entry_updates(entry.entry_ref(), p.kind, p.refresh)
            .await
            .map_err(crate::runtime::engine_error)?;
        ctx.runtime.announce_updates(checked.fresh);
        ctx.runtime.auto_update_server(entry);
        Ok(checked.updates)
    });

    on.handle_for::<ServerContentAvailableUpdates, _, _>(|_: Empty, ctx| async move {
        Ok(known_updates(&ctx, EntryKind::Server))
    });
    on.handle_for::<InstanceContentAvailableUpdates, _, _>(|_: Empty, ctx| async move {
        Ok(known_updates(&ctx, EntryKind::Instance))
    });

    on.twins::<ServerContentHold, InstanceContentHold, _, _>(|p, ctx| async move {
        if p.item.is_empty() {
            return Err(ErrorInfo::FieldRequired { field: Field::Item });
        }
        let (entry, _claim) = entry_held(&ctx, &p.target, Hold::live(JobKind::Content))?;
        ctx.runtime
            .engine()
            .hold_entry_content(entry.entry_ref(), p.kind, &p.item, p.held)
            .map_err(crate::runtime::engine_error)?;
        ctx.runtime.plugins().content_changed(entry.kind, &entry.id);
        Ok(Empty {})
    });

    on.twins::<ServerContentMatches, InstanceContentMatches, _, _>(|p, ctx| async move {
        let entry = entry_for(&ctx, &p.target, Intent::Read)?;
        let matches = ctx
            .runtime
            .engine()
            .entry_content_matches(entry.entry_ref(), p.kind, &p.item)
            .await
            .map_err(crate::runtime::engine_error)?;
        Ok(matches)
    });

    on.handle_for::<ServerContentSetVersion, _, _>(set_version::<ServerContentSetVersion>);
    on.handle_for::<InstanceContentSetVersion, _, _>(set_version::<InstanceContentSetVersion>);
}

async fn add<C>(p: EntryContentAddParams, ctx: HandlerContext) -> ServiceResult<JobStarted>
where
    C: Job<Progress = ProvisionProgress, Done = ContentDone>,
{
    require_content_items(&p.spec)?;
    let (entry, claim) = entry_held(&ctx, &p.target, Hold::stopped(JobKind::Content))?;
    let warnings = guard_install(&ctx, &entry, p.spec.kind, p.spec.items.clone()).await?;
    let id = ctx.jobs().start_content::<C>(
        ContentJob::Add {
            entry,
            spec: p.spec,
        },
        p.id,
        claim,
        warnings,
    );
    Ok(JobStarted { id })
}

async fn update<C>(p: EntryContentUpdateParams, ctx: HandlerContext) -> ServiceResult<JobStarted>
where
    C: Job<Progress = ProvisionProgress, Done = ContentDone>,
{
    require_item_names(&p.items)?;
    require_one_for_file(&p.items, &p.path)?;
    let (entry, claim) = entry_held(&ctx, &p.target, Hold::stopped(JobKind::Content))?;
    let named = p.items.iter().map(|item| named(item, "")).collect();
    let warnings = guard_install(&ctx, &entry, p.kind, named).await?;
    let id = ctx.jobs().start_content::<C>(
        ContentJob::Update {
            entry,
            kind: p.kind,
            items: p.items,
            path: p.path,
        },
        p.id,
        claim,
        warnings,
    );
    Ok(JobStarted { id })
}

async fn set_version<C>(
    p: EntryContentSetVersionParams,
    ctx: HandlerContext,
) -> ServiceResult<JobStarted>
where
    C: Job<Progress = ProvisionProgress, Done = ContentDone>,
{
    if p.item.is_empty() || p.version.is_empty() {
        return Err(ErrorInfo::FieldsRequired {
            fields: vec![Field::Item, Field::Version],
        });
    }
    let (entry, claim) = entry_held(&ctx, &p.target, Hold::stopped(JobKind::Content))?;
    let warnings = guard_install(&ctx, &entry, p.kind, vec![named(&p.item, &p.version)]).await?;
    let id = ctx.jobs().start_content::<C>(
        ContentJob::SetVersion {
            entry,
            kind: p.kind,
            item: p.item,
            version: p.version,
            source: p.source,
        },
        p.id,
        claim,
        warnings,
    );
    Ok(JobStarted { id })
}

fn named(project: &str, version: &str) -> ContentAddItem {
    ContentAddItem {
        project: project.to_owned(),
        version: version.to_owned(),
        ..ContentAddItem::default()
    }
}

async fn guard_install(
    ctx: &HandlerContext,
    entry: &crate::runtime::JobEntry,
    kind: ContentKind,
    items: Vec<ContentAddItem>,
) -> Result<Vec<WarningInfo>, ErrorInfo> {
    let check = InstallCheck {
        entry: EntryTarget::new(entry.kind, entry.id.clone()),
        kind,
        items,
    };
    let guarded = ctx
        .runtime
        .plugins()
        .before_content_install(check, &ctx.caller.chain())
        .await;
    if let Some(said) = guarded.vetoed {
        tracing::info!(entry = %entry.id, plugin = %said.plugin, "install vetoed by a plugin");
        return Err(ErrorInfo::HookVetoed {
            plugin: said.plugin,
            hook: "before-content-install".into(),
            reason: said.text,
        });
    }
    Ok(guarded
        .warnings
        .into_iter()
        .map(|said| WarningInfo::ContentInstallWarned {
            plugin: said.plugin,
            detail: said.text,
        })
        .collect())
}

fn known_updates(ctx: &HandlerContext, kind: EntryKind) -> Vec<EntryUpdates> {
    let mut known = ctx.runtime.engine().known_updates();
    known.retain(|entry| entry.target.kind == kind);
    known
}
