use std::collections::HashSet;
use std::io;

use super::Format;
use crate::instance::sync::entry::Values;

const KEPT_BY_GAME: usize = 50;

pub struct Commands;

impl Format for Commands {
    fn file(&self) -> &'static str {
        "command_history.txt"
    }

    fn limit(&self) -> Option<usize> {
        Some(KEPT_BY_GAME)
    }

    fn blank(&self, _data_version: Option<i32>) -> Vec<u8> {
        Vec::new()
    }

    fn read(&self, file: &[u8]) -> io::Result<Values> {
        let text = str::from_utf8(file).map_err(io::Error::other)?;
        let mut seen = HashSet::new();
        let mut commands: Values = text
            .lines()
            .rev()
            .filter(|line| !line.is_empty() && seen.insert(*line))
            .map(|line| (line.to_owned(), String::new()))
            .collect();
        commands.reverse();
        Ok(commands)
    }

    fn write(&self, _file: &[u8], values: &Values) -> io::Result<Vec<u8>> {
        Ok(values
            .iter()
            .flat_map(|(command, _)| [command.as_str(), "\n"])
            .collect::<String>()
            .into_bytes())
    }
}
