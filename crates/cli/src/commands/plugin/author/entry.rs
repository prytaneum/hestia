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

/// A blob worker inherits the frame's `script-src 'nonce-...'`, which blocks what the entry would
/// load or compile at run time; this finds it while the author can still fix it. A textual scan:
/// the same words inside a string literal are reported too.
pub fn problems(name: &str, entry: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let size = gzipped(entry);
    if size > GZIP_MAX {
        found.push(format!(
            "{name} is {size} bytes gzipped; an entry may be at most {GZIP_MAX}"
        ));
    }
    let Ok(text) = std::str::from_utf8(entry) else {
        return found;
    };
    for (what, present) in [
        ("a dynamic import()", calls(text, "import", true)),
        ("an eval()", calls(text, "eval", false)),
        ("a Function constructor", calls(text, "Function", false)),
    ] {
        if present {
            found.push(format!(
                "{name} holds {what}, which the frame's script policy blocks; build the module as one self-contained file"
            ));
        }
    }
    found
}
