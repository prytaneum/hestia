use client::ClientError;
use serde::Serialize;

use crate::app::App;
use crate::ui::Table;

#[derive(Serialize)]
struct Row {
    name: String,
    endpoint: String,
    current: bool,
}

pub fn run(app: &App) -> Result<(), ClientError> {
    let current = app.store.current()?;
    let rows: Vec<Row> = app
        .store
        .list()?
        .into_iter()
        .map(|context| Row {
            current: context.name == current,
            endpoint: context.endpoint.to_string(),
            name: context.name,
        })
        .collect();
    app.output.show(&rows, |rows| {
        Table::new(
            ["", "NAME", "ENDPOINT"],
            rows.iter().map(|row| {
                let marker = if row.current { "*" } else { "" };
                [marker.to_owned(), row.name.clone(), row.endpoint.clone()]
            }),
        )
    })
}
