//! Third-party content: the source catalogue and the per-entry install surface.

use proto::content::{
    ContentAddSpec, ContentDone, ContentInspect, ContentKind, ContentListResult, ContentProjectGet,
    ContentResolveUrl, ContentSearch, ContentSources, ContentVersions, EntryContentAddParams,
    EntryContentSetVersionParams, EntryContentUpdateParams, EntryUpdates, InstanceContentAdd,
    InstanceContentAvailableUpdates, InstanceContentCheckUpdates, InstanceContentEnable,
    InstanceContentHold, InstanceContentList, InstanceContentMatches, InstanceContentRemove,
    InstanceContentSetVersion, InstanceContentUpdate, ServerContentAdd,
    ServerContentAvailableUpdates, ServerContentCheckUpdates, ServerContentEnable,
    ServerContentHold, ServerContentList, ServerContentMatches, ServerContentRemove,
    ServerContentSetVersion, ServerContentUpdate,
};
use proto::error::{EntryKind, ErrorInfo, Field, Task, Unsupported};
use proto::game::ProvisionProgress;
use proto::wire::{Job, JobStarted};
use proto::Empty;

use super::guards::{entry_for, entry_held, require_field, Hold, Intent};
use crate::jobs::ContentJob;
use crate::router::{Caller, Channels, HandlerContext, ServiceResult};
use crate::runtime::JobKind;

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
            .map_err(engine::error_info)
    });

    on.handle::<ContentProjectGet, _, _>(|p, ctx| async move {
        require_field(&p.project, Field::Project)?;
        ctx.runtime
            .engine()
            .content()
            .project(&p.source, &p.project, p.kind)
            .await
            .map_err(engine::error_info)
    });

    on.handle::<ContentResolveUrl, _, _>(|p, ctx| async move {
        require_field(&p.url, Field::Url)?;
        ctx.runtime
            .engine()
            .content()
            .resolve_url(&p.url)
            .await
            .map_err(engine::error_info)
    });

    on.handle::<ContentVersions, _, _>(|mut q, ctx| async move {
        require_field(&q.project, Field::Project)?;
        let engine = ctx.runtime.engine();
        q.loaders = engine.minecraft().declared_loaders(&q.loaders);
        engine
            .content()
            .versions(&q)
            .await
            .map_err(engine::error_info)
    });

    on.handle::<ContentInspect, _, _>(|p, ctx| async move {
        require_field(&p.path, Field::Path)?;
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
            .map_err(engine::error_info)?;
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
            .map_err(engine::error_info)?;
        ctx.runtime.plugins().content_changed(entry.kind, &entry.id);
        Ok(Empty {})
    });

    on.handle_for::<ServerContentUpdate, _, _>(update::<ServerContentUpdate>);
    on.handle_for::<InstanceContentUpdate, _, _>(update::<InstanceContentUpdate>);

    on.twins::<ServerContentEnable, InstanceContentEnable, _, _>(|p, ctx| async move {
        require_field(&p.item, Field::Item)?;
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
            Err(e) => Err(engine::error_info(e)),
        }
    });

    on.twins::<ServerContentCheckUpdates, InstanceContentCheckUpdates, _, _>(|p, ctx| async move {
        let entry = entry_for(&ctx, &p.target, Intent::Read)?;
        let checked = ctx
            .runtime
            .engine()
            .check_entry_updates(entry.entry_ref(), p.kind, p.refresh)
            .await
            .map_err(engine::error_info)?;
        ctx.runtime.announce_updates(checked.fresh);
        if matches!(ctx.caller, Caller::Client) {
            ctx.runtime.auto_update_server(entry);
        }
        Ok(checked.updates)
    });

    on.handle_for::<ServerContentAvailableUpdates, _, _>(|_: Empty, ctx| async move {
        Ok(known_updates(&ctx, EntryKind::Server))
    });
    on.handle_for::<InstanceContentAvailableUpdates, _, _>(|_: Empty, ctx| async move {
        Ok(known_updates(&ctx, EntryKind::Instance))
    });

    on.twins::<ServerContentHold, InstanceContentHold, _, _>(|p, ctx| async move {
        require_field(&p.item, Field::Item)?;
        let (entry, _claim) = entry_held(&ctx, &p.target, Hold::live(JobKind::Content))?;
        ctx.runtime
            .engine()
            .hold_entry_content(entry.entry_ref(), p.kind, &p.item, p.held)
            .map_err(engine::error_info)?;
        ctx.runtime.plugins().content_changed(entry.kind, &entry.id);
        Ok(Empty {})
    });

    on.twins::<ServerContentMatches, InstanceContentMatches, _, _>(|p, ctx| async move {
        let entry = entry_for(&ctx, &p.target, Intent::Read)?;
        ctx.runtime
            .engine()
            .entry_content_matches(entry.entry_ref(), p.kind, &p.item)
            .await
            .map_err(engine::error_info)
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
    let id = ctx.jobs().start_content::<C>(
        ContentJob::Add {
            entry,
            spec: p.spec,
        },
        p.id,
        claim,
        ctx.caller.chain(),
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
    let id = ctx.jobs().start_content::<C>(
        ContentJob::Update {
            entry,
            kind: p.kind,
            items: p.items,
            path: p.path,
        },
        p.id,
        claim,
        ctx.caller.chain(),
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
        ctx.caller.chain(),
    );
    Ok(JobStarted { id })
}

fn known_updates(ctx: &HandlerContext, kind: EntryKind) -> Vec<EntryUpdates> {
    let mut known = ctx.runtime.engine().known_updates();
    known.retain(|entry| entry.target.kind == kind);
    known
}

fn require_content_items(spec: &ContentAddSpec) -> Result<(), ErrorInfo> {
    if spec.items.is_empty() {
        return Err(ErrorInfo::NothingToDo {
            what: Task::Install,
        });
    }
    for item in &spec.items {
        let picked = [&item.project, &item.url, &item.path]
            .iter()
            .filter(|s| !s.is_empty())
            .count();
        if picked != 1 {
            return Err(ErrorInfo::MutuallyExclusive {
                options: Field::CONTENT_SOURCES.to_vec(),
            });
        }
    }
    if !spec.worlds.is_empty() && spec.kind != ContentKind::DataPack {
        return Err(ErrorInfo::UnsupportedOperation {
            reason: Unsupported::WorldsForDatapacksOnly,
        });
    }
    Ok(())
}

/// A blank reference compares equal to every local-file item's empty project
/// id, so it would silently select those; it is never a name. An empty batch is
/// legal — it means every item of the kind.
fn require_item_names(items: &[String]) -> Result<(), ErrorInfo> {
    match items.iter().any(|item| item.is_empty()) {
        true => Err(ErrorInfo::FieldRequired { field: Field::Item }),
        false => Ok(()),
    }
}

fn require_one_for_file(items: &[String], path: &str) -> Result<(), ErrorInfo> {
    match path.is_empty() || items.len() == 1 {
        true => Ok(()),
        false => Err(ErrorInfo::UnsupportedOperation {
            reason: Unsupported::FileUpdatesOneItem,
        }),
    }
}

#[cfg(test)]
mod tests {
    use proto::content::ContentAddItem;

    use super::*;

    #[test]
    fn a_batch_names_one_source_per_item_and_worlds_only_for_datapacks() {
        let item = |project: &str, url: &str| ContentAddItem {
            project: project.into(),
            url: url.into(),
            ..ContentAddItem::default()
        };
        let spec = |kind, items, worlds: &[&str]| ContentAddSpec {
            kind,
            items,
            worlds: worlds.iter().map(|world| world.to_string()).collect(),
            ..ContentAddSpec::default()
        };
        let url = "https://modrinth.com/mod/sodium";
        for (case, batch, accepted) in [
            ("an empty batch", spec(ContentKind::Mod, vec![], &[]), false),
            (
                "no selector",
                spec(ContentKind::Mod, vec![item("", "")], &[]),
                false,
            ),
            (
                "two selectors",
                spec(ContentKind::Mod, vec![item("sodium", url)], &[]),
                false,
            ),
            (
                "worlds on a mod",
                spec(ContentKind::Mod, vec![item("sodium", "")], &["world"]),
                false,
            ),
            (
                "worlds on a datapack",
                spec(
                    ContentKind::DataPack,
                    vec![item("terralith", "")],
                    &["world"],
                ),
                true,
            ),
        ] {
            assert_eq!(require_content_items(&batch).is_ok(), accepted, "{case}");
        }
    }

    #[test]
    fn a_blank_reference_in_a_batch_is_refused() {
        assert!(require_item_names(&["sodium".to_string()]).is_ok());
        assert!(require_item_names(&[]).is_ok(), "empty means every item");
        assert!(require_item_names(&["sodium".to_string(), String::new()]).is_err());
    }
}
