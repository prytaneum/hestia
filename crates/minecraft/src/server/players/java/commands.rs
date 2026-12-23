use crate::server::players::PlayerChange;

pub(in crate::server::players) fn change(
    namespace: &str,
    change: &PlayerChange,
    name: &str,
) -> String {
    let (command, reason) = match change {
        PlayerChange::Op => ("op", None),
        PlayerChange::Deop => ("deop", None),
        PlayerChange::Allow => ("whitelist add", None),
        PlayerChange::Disallow => ("whitelist remove", None),
        PlayerChange::Ban { reason } => ("ban", reason.as_deref()),
        PlayerChange::Pardon => ("pardon", None),
        PlayerChange::Kick { reason } => ("kick", reason.as_deref()),
    };
    match reason {
        Some(reason) => format!("{namespace}{command} {name} {reason}"),
        None => format!("{namespace}{command} {name}"),
    }
}

pub(in crate::server::players) fn whitelist(namespace: &str, enabled: bool) -> String {
    let state = if enabled { "on" } else { "off" };
    format!("{namespace}whitelist {state}")
}
