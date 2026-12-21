use std::path::PathBuf;

const PLACEHOLDER: &str = "${";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum QuickPlayTarget {
    World(String),
    Server(String),
    LegacyServer {
        host: String,
        port: u16,
    },
    InjectedServer {
        host: String,
        port: u16,
        agent: PathBuf,
    },
}

pub(crate) fn is_safe(value: &str) -> bool {
    !value.is_empty() && !value.contains(PLACEHOLDER) && !value.chars().any(char::is_control)
}

pub(crate) fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for (index, c) in value.chars().enumerate() {
        if c == '\\' {
            escaped.push_str("\\\\");
        } else if c.is_ascii() && !(index == 0 && c == '-') {
            escaped.push(c);
        } else {
            for unit in c.encode_utf16(&mut [0; 2]) {
                escaped.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    escaped
}
