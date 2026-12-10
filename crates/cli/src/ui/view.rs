use super::cell::Cell;

pub enum View {
    Line(String),
    Note(String),
    /// A degraded outcome of an operation that otherwise succeeded.
    Warning(String),
    Detail(Vec<(String, Cell)>),
    /// Under `--json`, one object with a leading `state`.
    Status {
        state: String,
        rows: Vec<(String, Cell)>,
    },
    /// `keys` name the columns under `--json`, one per header.
    Table {
        title: String,
        headers: Vec<String>,
        keys: Vec<String>,
        rows: Vec<Vec<Cell>>,
    },
    /// `[]` under `--json`, so a script never has to tell an empty list from a
    /// message.
    Empty(String),
}

/// The machine key for a display label: lowercased, every run of other
/// characters becoming one `_`.
pub fn key_of(label: &str) -> String {
    label
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("_")
}

fn rows_of<K: Into<String>, V: Into<Cell>>(
    rows: impl IntoIterator<Item = (K, V)>,
) -> Vec<(String, Cell)> {
    rows.into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect()
}

impl View {
    pub fn line(text: impl Into<String>) -> View {
        View::Line(text.into())
    }

    pub fn note(text: impl Into<String>) -> View {
        View::Note(text.into())
    }

    pub fn empty(text: impl Into<String>) -> View {
        View::Empty(text.into())
    }

    pub fn warning(text: impl Into<String>) -> View {
        View::Warning(text.into())
    }

    pub fn detail<K: Into<String>, V: Into<Cell>>(rows: impl IntoIterator<Item = (K, V)>) -> View {
        View::Detail(rows_of(rows))
    }

    pub fn status<K: Into<String>, V: Into<Cell>>(
        state: impl Into<String>,
        rows: impl IntoIterator<Item = (K, V)>,
    ) -> View {
        View::Status {
            state: state.into(),
            rows: rows_of(rows),
        }
    }

    pub fn table<C: Into<Cell>>(
        title: impl Into<String>,
        headers: impl IntoIterator<Item = impl Into<String>>,
        rows: Vec<Vec<C>>,
    ) -> View {
        let headers: Vec<String> = headers.into_iter().map(Into::into).collect();
        View::Table {
            title: title.into(),
            keys: headers.iter().map(|header| key_of(header)).collect(),
            headers,
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
        }
    }

    pub fn keyed<'a>(mut self, names: impl IntoIterator<Item = &'a str>) -> View {
        if let View::Table { keys, .. } = &mut self {
            *keys = names.into_iter().map(str::to_owned).collect();
        }
        self
    }
}
