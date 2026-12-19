use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::game::{Coordinate, GameError, Side, SidedData};
use crate::install::resources::contained;

pub(super) enum Value {
    Path(PathBuf),
    Text(String),
}

impl Value {
    fn render(&self) -> String {
        match self {
            Self::Path(path) => path.to_string_lossy().into_owned(),
            Self::Text(text) => text.clone(),
        }
    }
}

pub(super) struct Variables {
    libraries: PathBuf,
    values: BTreeMap<String, Value>,
}

impl Variables {
    pub(super) fn new(
        libraries: &Path,
        data: &BTreeMap<String, SidedData>,
        side: Side,
        builtins: impl IntoIterator<Item = (&'static str, Value)>,
    ) -> Result<Self, GameError> {
        let mut values = BTreeMap::new();
        for (key, entry) in data {
            values.insert(key.clone(), parse(libraries, entry.get(side))?);
        }
        values.extend(
            builtins
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value)),
        );
        Ok(Self {
            libraries: libraries.to_path_buf(),
            values,
        })
    }

    pub(super) fn library(&self, name: &str) -> Result<PathBuf, GameError> {
        library(&self.libraries, name)
    }

    pub(super) fn render(&self, argument: &str) -> Result<String, GameError> {
        if let Some(name) = bracketed(argument) {
            return Ok(self.library(name)?.to_string_lossy().into_owned());
        }
        Ok(self
            .values
            .iter()
            .fold(argument.to_owned(), |argument, (key, value)| {
                argument.replace(&token(key), &value.render())
            }))
    }

    pub(super) fn paths(&self, argument: &str) -> Result<Vec<PathBuf>, GameError> {
        if let Some(name) = bracketed(argument) {
            return Ok(vec![self.library(name)?]);
        }
        Ok(self
            .values
            .iter()
            .filter(|(key, _)| argument.contains(&token(key)))
            .filter_map(|(_, value)| match value {
                Value::Path(path) => Some(path.clone()),
                Value::Text(_) => None,
            })
            .collect())
    }
}

fn parse(libraries: &Path, raw: &str) -> Result<Value, GameError> {
    if let Some(name) = bracketed(raw) {
        return library(libraries, name).map(Value::Path);
    }
    let text = raw
        .strip_prefix('\'')
        .and_then(|raw| raw.strip_suffix('\''))
        .unwrap_or(raw);
    Ok(Value::Text(text.to_owned()))
}

fn library(libraries: &Path, name: &str) -> Result<PathBuf, GameError> {
    let coordinate =
        Coordinate::parse(name).ok_or_else(|| GameError::UnsafePath(name.to_owned()))?;
    contained(libraries, &coordinate.path())
}

fn bracketed(raw: &str) -> Option<&str> {
    raw.strip_prefix('[')?.strip_suffix(']')
}

fn token(key: &str) -> String {
    format!("{{{key}}}")
}
