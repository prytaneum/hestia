const MAX_CHARS: usize = 64;

pub(super) fn label(raw: &str) -> Option<String> {
    let label = raw.trim();
    let count = label.chars().count();
    (count > 0 && count <= MAX_CHARS && !label.chars().any(char::is_control))
        .then(|| label.to_owned())
}
