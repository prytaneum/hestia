//! Table and detail cells more than one command shows.

use std::time::{SystemTime, UNIX_EPOCH};

use client::proto::entry::DiskBreakdown;
use client::proto::instance::WorldInfo;

use crate::ui::Cell;

pub fn disk_rows(total_bytes: u64, breakdown: &DiskBreakdown) -> [(&'static str, Cell); 5] {
    [
        ("disk", Cell::bytes(total_bytes)),
        ("disk worlds", Cell::bytes(breakdown.worlds_bytes)),
        ("disk content", Cell::bytes(breakdown.content_bytes)),
        ("disk backups", Cell::bytes(breakdown.backups_bytes)),
        (
            "disk other",
            Cell::bytes(breakdown.other_bytes(total_bytes)),
        ),
    ]
}

/// Coarse "how long ago" label for a unix timestamp.
pub fn age_label(created_unix: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let secs = now.saturating_sub(created_unix).max(0);
    match secs {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{}m ago", secs / 60),
        3600..=86_399 => format!("{}h ago", secs / 3600),
        _ => format!("{}d ago", secs / 86_400),
    }
}

pub fn age_cell(unix: i64) -> Cell {
    Cell::time(unix, age_label(unix))
}

pub fn last_played_cell(last_played_unix: Option<i64>) -> Cell {
    last_played_unix.map_or_else(|| Cell::absent("-"), age_cell)
}

/// The world's game mode, with the flags that change how it plays.
pub fn world_mode_cell(world: &WorldInfo) -> Cell {
    if !world.read {
        return Cell::absent("unreadable");
    }
    let mut label = world.game_mode.to_string();
    if world.hardcore {
        label.push_str(" hardcore");
    } else {
        label = format!("{label} ({})", world.difficulty);
    }
    if world.cheats {
        label.push_str(" +cheats");
    }
    Cell::token(label, &world.game_mode)
}
