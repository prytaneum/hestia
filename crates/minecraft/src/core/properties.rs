use std::fmt::Write;

pub(crate) struct Properties {
    lines: Vec<String>,
    latin1: bool,
}

impl Properties {
    pub(crate) fn decode(bytes: &[u8]) -> Self {
        let (text, latin1) = match std::str::from_utf8(bytes) {
            Ok(text) => (text.to_owned(), false),
            Err(_) => (bytes.iter().map(|&byte| char::from(byte)).collect(), true),
        };
        Self {
            lines: text.lines().map(str::to_owned).collect(),
            latin1,
        }
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let text: String = self.lines.iter().map(|line| format!("{line}\n")).collect();
        if self.latin1 {
            text.chars()
                .map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
                .collect()
        } else {
            text.into_bytes()
        }
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (String, String)> + '_ {
        self.lines.iter().filter_map(|line| entry(line))
    }

    pub(crate) fn get(&self, key: &str) -> Option<String> {
        self.entries()
            .filter(|(name, _)| name == key)
            .last()
            .map(|(_, value)| value)
    }

    pub(crate) fn set(&mut self, key: &str, value: &str) {
        let line = format!("{}={}", escape(key, true), escape(value, false));
        let mut found = false;
        for existing in &mut self.lines {
            if entry(existing).is_some_and(|(name, _)| name == key) {
                existing.clone_from(&line);
                found = true;
            }
        }
        if !found {
            self.lines.push(line);
        }
    }

    pub(crate) fn remove(&mut self, key: &str) {
        self.lines
            .retain(|line| entry(line).is_none_or(|(name, _)| name != key));
    }
}

fn is_blank(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\x0c')
}

fn entry(line: &str) -> Option<(String, String)> {
    let line = line.trim_start_matches(is_blank);
    if line.is_empty() || line.starts_with(['#', '!']) {
        return None;
    }
    let mut escaped = false;
    let end = line
        .char_indices()
        .find(|&(_, c)| {
            let separator = !escaped && (c == '=' || c == ':' || is_blank(c));
            escaped = !escaped && c == '\\';
            separator
        })
        .map_or(line.len(), |(index, _)| index);
    let (key, rest) = line.split_at(end);
    let rest = rest.trim_start_matches(is_blank);
    let rest = rest.strip_prefix(['=', ':']).unwrap_or(rest);
    Some((unescape(key), unescape(rest.trim_start_matches(is_blank))))
}

fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut units = Vec::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('f') => out.push('\x0c'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Ok(unit) = u16::from_str_radix(&hex, 16) {
                    units.push(unit);
                }
                if !chars.as_str().starts_with("\\u") {
                    out.push_str(&String::from_utf16_lossy(&units));
                    units.clear();
                }
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

fn escape(raw: &str, key: bool) -> String {
    let mut out = String::with_capacity(raw.len());
    for (index, c) in raw.chars().enumerate() {
        match c {
            ' ' if key || index == 0 => out.push_str("\\ "),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\x0c' => out.push_str("\\f"),
            '=' | ':' | '#' | '!' => {
                out.push('\\');
                out.push(c);
            }
            ' '..='~' => out.push(c),
            _ => {
                let mut units = [0; 2];
                for unit in c.encode_utf16(&mut units) {
                    let _ = write!(out, "\\u{unit:04X}");
                }
            }
        }
    }
    out
}
