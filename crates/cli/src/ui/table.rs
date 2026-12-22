use std::fmt::{self, Display};

use clap::builder::styling::Style;

const HEADER: Style = Style::new().bold();
const COLUMN_GAP: &str = "  ";

pub struct Table<const N: usize> {
    headers: [&'static str; N],
    rows: Vec<[String; N]>,
}

impl<const N: usize> Table<N> {
    pub fn new(headers: [&'static str; N], rows: impl IntoIterator<Item = [String; N]>) -> Self {
        Self {
            headers,
            rows: rows.into_iter().collect(),
        }
    }
}

impl<const N: usize> Display for Table<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let widths: [usize; N] = std::array::from_fn(|column| {
            self.rows
                .iter()
                .map(|row| row[column].chars().count())
                .fold(self.headers[column].len(), usize::max)
        });
        let headers = line(&self.headers, widths);
        write!(f, "{HEADER}{headers}{HEADER:#}")?;
        for row in &self.rows {
            write!(f, "\n{}", line(row, widths))?;
        }
        Ok(())
    }
}

fn line<const N: usize>(cells: &[impl Display; N], widths: [usize; N]) -> String {
    let cells: Vec<String> = cells
        .iter()
        .zip(widths)
        .map(|(cell, width)| format!("{cell:width$}"))
        .collect();
    cells.join(COLUMN_GAP).trim_end().to_owned()
}
