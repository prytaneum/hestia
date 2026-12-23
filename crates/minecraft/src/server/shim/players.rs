use regex::Regex;

use super::protocol::Online;
use crate::server::provider::PlayerLines;

const NAME: &str = "name";

pub struct PlayerTracker {
    joined: Regex,
    left: Regex,
}

impl PlayerTracker {
    pub fn new(lines: &PlayerLines) -> Result<Self, regex::Error> {
        Ok(Self {
            joined: Regex::new(&lines.joined)?,
            left: Regex::new(&lines.left)?,
        })
    }

    pub fn follow(&self, online: &mut Online, at: u64, line: &str) {
        if let Some(name) = name(&self.joined, line) {
            online.insert(name.to_owned(), at);
        } else if let Some(name) = name(&self.left, line) {
            online.remove(name);
        }
    }
}

fn name<'a>(pattern: &Regex, line: &'a str) -> Option<&'a str> {
    Some(pattern.captures(line)?.name(NAME)?.as_str())
}
