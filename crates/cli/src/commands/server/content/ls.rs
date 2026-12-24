use api::content::ListContent;
use client::ClientError;

use super::label;
use crate::app::App;
use crate::ui::Table;

pub async fn run(app: &App, server: String) -> Result<(), ClientError> {
    let route = ListContent { server, kind: None };
    let files = app.client()?.send(&route, &()).await?;
    app.output.show(&files, |files| {
        Table::new(
            ["NAME", "KIND", "VERSION", "SOURCE", "ENABLED", "FILE"],
            files.iter().map(|file| {
                [
                    file.name.clone(),
                    label(file.kind).to_owned(),
                    file.source
                        .as_ref()
                        .map_or_else(|| "-".to_owned(), |source| source.version.clone()),
                    file.source
                        .as_ref()
                        .map_or_else(|| "-".to_owned(), |source| source.provider.clone()),
                    if file.enabled { "yes" } else { "no" }.to_owned(),
                    file.file_name.clone(),
                ]
            }),
        )
    })?;
    if files.is_empty() {
        app.output.note(format_args!(
            "No content yet, find some with `hestia server content search {} <text>`",
            route.server
        ));
    }
    Ok(())
}
