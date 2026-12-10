//! Label and number formatting shared by the browse and management views.

use client::proto::content::{
    ContentKind, ContentVersion, InstalledContent, ReleaseChannel, SideSupport,
};

use crate::support::names::Names;
use crate::ui::components::Picker;
use crate::ui::{Cell, PickerItem};

pub(super) fn source_label(
    item: &InstalledContent,
    unavailable: &[String],
    names: &Names,
) -> String {
    let source = names.show(&item.source);
    let label = if item.project_id.is_empty() {
        source
    } else {
        format!("{source} ({})", item.version_number)
    };
    if unavailable.contains(&item.source) {
        format!("{label}, unavailable")
    } else {
        label
    }
}

pub(super) fn side_label(side: SideSupport) -> String {
    match side {
        SideSupport::Required => "required",
        SideSupport::Optional => "optional",
        SideSupport::Unsupported => "unsupported",
        SideSupport::Unknown => "unknown",
    }
    .to_string()
}

pub(super) fn channel_label(channel: ReleaseChannel) -> &'static str {
    match channel {
        ReleaseChannel::Release => "release",
        ReleaseChannel::Beta => "beta",
        ReleaseChannel::Alpha => "alpha",
    }
}

/// 180204729 → `180.2M`.
pub(in crate::commands) fn compact(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

pub(super) fn truncate(text: &str, max: usize) -> String {
    let flat = text.replace('\n', " ");
    if flat.chars().count() <= max {
        return flat;
    }
    let mut out: String = flat.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// The folder name of a stored world path (`saves/<name>`), which is how the
/// pickers name it.
pub(super) fn world_name(world: &str) -> Option<&str> {
    let name = world.rsplit('/').next().unwrap_or(world);
    (!name.is_empty()).then_some(name)
}

/// The worlds a datapack loads in, `all` when it follows every world.
pub(super) fn world_label(item: &InstalledContent) -> String {
    if item.kind != ContentKind::DataPack {
        return "-".to_string();
    }
    match item.worlds.is_empty() {
        true => "all".to_string(),
        false => item
            .worlds
            .iter()
            .filter_map(|w| world_name(w))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// `--json`: the folder names, `[]` for `all`, null for content with no world.
pub(super) fn world_cell(item: &InstalledContent) -> Cell {
    if item.kind != ContentKind::DataPack {
        return Cell::absent(world_label(item));
    }
    let names: Vec<&str> = item.worlds.iter().filter_map(|w| world_name(w)).collect();
    Cell::list(world_label(item), names)
}

pub(super) fn side_cell(side: SideSupport) -> Cell {
    Cell::token(side_label(side), &side)
}

pub(super) fn channel_cell(channel: ReleaseChannel) -> Cell {
    Cell::token(channel_label(channel), &channel)
}

pub(super) fn compact_cell(n: u64) -> Cell {
    Cell::typed(compact(n), n)
}

/// The picker, with the versions its indices point into.
pub(super) fn version_picker(versions: &[ContentVersion]) -> (Picker, Vec<ContentVersion>) {
    let items: Vec<PickerItem> = versions
        .iter()
        .map(|v| PickerItem {
            label: v.version_number.clone(),
            tag: format!(
                "{} · {}",
                channel_label(v.channel),
                v.game_versions.join(", ")
            ),
            stable: v.channel == ReleaseChannel::Release,
        })
        .collect();
    (Picker::new(items), versions.to_vec())
}
