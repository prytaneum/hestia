pub fn label(raw: &str, max_chars: usize) -> Option<String> {
    let label = raw.trim();
    let count = label.chars().count();
    (count > 0 && count <= max_chars && !label.chars().any(char::is_control))
        .then(|| label.to_owned())
}
