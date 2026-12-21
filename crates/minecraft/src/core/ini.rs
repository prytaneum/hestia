use std::collections::HashMap;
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
