const REASON_MAX: usize = 200;

/// The first plugin to stop what a hook was about. `reason` is capped and has no control
/// characters.
#[derive(Debug, PartialEq, Eq)]
pub struct Vetoed {
    pub plugin: String,
    pub reason: String,
}

/// A veto reason reaches the user's screen, so a plugin cannot send control characters or a wall
/// of text through it.
pub(crate) fn shown(reason: &str) -> String {
    reason
        .chars()
        .filter(|c| !c.is_control())
        .take(REASON_MAX)
        .collect()
}
