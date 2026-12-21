use std::collections::HashMap;
use std::fmt::Write;
use std::iter::Peekable;
use std::str::Chars;

pub(crate) fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with(['[', '#', ';']))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_owned(), unescape(value.trim())))
        .collect()
}

pub(crate) fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    if value.starts_with('@') {
        out.push('@');
    }
    let mut quoted = value.starts_with(' ') || value.ends_with(' ');
    let mut hex_follows = false;
    for ch in value.chars() {
        if matches!(ch, ';' | ',' | '=') {
            quoted = true;
        }
        if hex_follows && ch.is_ascii_hexdigit() {
            let _ = write!(out, "\\x{:x}", u32::from(ch));
            continue;
        }
        hex_follows = false;
        match ch {
            '\0' => {
                out.push_str("\\0");
                hex_follows = true;
            }
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{b}' => out.push_str("\\v"),
            '"' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            ch if u32::from(ch) <= 0x1f => {
                let _ = write!(out, "\\x{:x}", u32::from(ch));
                hex_follows = true;
            }
            ch => out.push(ch),
        }
    }
    if quoted { format!("\"{out}\"") } else { out }
}

fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' => quoted = !quoted,
            ';' if !quoted => break,
            '\\' => match chars.next() {
                Some('a') => out.push('\u{7}'),
                Some('b') => out.push('\u{8}'),
                Some('f') => out.push('\u{c}'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('v') => out.push('\u{b}'),
                Some('x') => out.push(code(&mut chars, 16, 0)),
                Some(digit @ '0'..='7') => {
                    out.push(code(&mut chars, 8, digit.to_digit(8).unwrap_or_default()));
                }
                Some(other) => out.push(other),
                None => {}
            },
            ch => out.push(ch),
        }
    }
    match out.strip_prefix("@@") {
        Some(rest) => format!("@{rest}"),
        None => out,
    }
}

fn code(chars: &mut Peekable<Chars<'_>>, radix: u32, start: u32) -> char {
    let mut value = start;
    while let Some(digit) = chars.peek().and_then(|next| next.to_digit(radix)) {
        value = value.saturating_mul(radix).saturating_add(digit);
        chars.next();
    }
    char::from_u32(value).unwrap_or('\u{fffd}')
}
