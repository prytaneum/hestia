use std::collections::HashMap;
use std::io;

use super::Format;
use crate::instance::sync::entry::Values;
use crate::instance::sync::options::{self, translate};

const VERSION: &str = "version";

pub struct Options;

impl Format for Options {
    fn file(&self) -> &'static str {
        "options.txt"
    }

    fn blank(&self, data_version: Option<i32>) -> Vec<u8> {
        data_version.map_or_else(Vec::new, |version| {
            format!("{VERSION}:{version}\n").into_bytes()
        })
    }

    fn read(&self, file: &[u8]) -> io::Result<Values> {
        let text = str::from_utf8(file).map_err(io::Error::other)?;
        let mut values = Values::new();
        for (key, raw) in text.lines().filter_map(|line| line.split_once(':')) {
            let Some((key, value)) = translate::read(key, raw) else {
                continue;
            };
            if !options::is_shareable(&key) {
                continue;
            }
            match values.iter_mut().find(|(known, _)| *known == key) {
                Some(entry) => entry.1 = value,
                None => values.push((key, value)),
            }
        }
        Ok(values)
    }

    fn write(&self, file: &[u8], values: &Values) -> io::Result<Vec<u8>> {
        let text = str::from_utf8(file).map_err(io::Error::other)?;
        let version = version(text);
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut missing: HashMap<&str, &str> = values
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect();
        let wanted = missing.clone();

        let mut written = String::with_capacity(text.len());
        for line in text.lines() {
            let settled = line.split_once(':').and_then(|(name, raw)| {
                let (key, current) = translate::read(name, raw)?;
                let value = *wanted.get(key.as_str())?;
                missing.remove(key.as_str());
                if current == value {
                    return None;
                }
                Some(format!("{name}:{}", translate::rewrite(name, raw, value)?))
            });
            written.push_str(settled.as_deref().unwrap_or(line));
            written.push_str(newline);
        }
        for (key, value) in values {
            if !missing.contains_key(key.as_str()) {
                continue;
            }
            for (name, raw) in translate::spell(key, value, version) {
                written.push_str(&name);
                written.push(':');
                written.push_str(&raw);
                written.push_str(newline);
            }
        }
        Ok(written.into_bytes())
    }
}

fn version(text: &str) -> i32 {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| *key == VERSION)
        .and_then(|(_, raw)| raw.trim().parse().ok())
        .unwrap_or_default()
}
