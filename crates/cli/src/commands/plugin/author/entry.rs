use std::io::Write;

use flate2::write::GzEncoder;
use flate2::Compression;

pub const GZIP_MAX: usize = 512 << 10;

fn gzipped(bytes: &[u8]) -> usize {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    let _ = encoder.write_all(bytes);
    encoder.finish().map_or(usize::MAX, |packed| packed.len())
}

fn calls(text: &str, word: &str, method_ok: bool) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let named = before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$');
        let method = method_ok && before == Some('.');
        !named && !method && text[at + word.len()..].trim_start().starts_with('(')
    })
}

pub fn oversize(name: &str, entry: &[u8]) -> Option<String> {
    let size = gzipped(entry);
    (size > GZIP_MAX)
        .then(|| format!("{name} is {size} bytes gzipped; an entry may be at most {GZIP_MAX}"))
}

/// A blob worker inherits the frame's `script-src 'nonce-...'`, which blocks what the entry would
/// load or compile at run time; this hints at it while the author can still fix it. A textual scan:
/// the same words inside a string literal are reported too, so it never fails a check.
pub fn hints(name: &str, entry: &[u8]) -> Vec<String> {
    let Ok(text) = std::str::from_utf8(entry) else {
        return Vec::new();
    };
    [
        ("a dynamic import()", calls(text, "import", true)),
        ("an eval()", calls(text, "eval", false)),
        ("a Function constructor", calls(text, "Function", false)),
    ]
    .into_iter()
    .filter(|(_, present)| *present)
    .map(|(what, _)| {
        format!("{name} may hold {what}, which the frame's script policy blocks at run time")
    })
    .collect()
}
