use api::clients::ListClients;
use client::ClientError;

use crate::app::App;
use crate::ui::{Table, date};

pub async fn run(app: &App) -> Result<(), ClientError> {
    let clients = app.list(ListClients).await?;
    app.output.show(&clients, |clients| {
        Table::new(
            ["NAME", "PAIRED", "ID"],
            clients.iter().map(|client| {
                [
                    client.name.clone(),
                    date(client.paired_at),
                    client.id.clone(),
                ]
            }),
        )
    })?;
    if clients.is_empty() {
        app.output
            .note("No paired clients, create a join token with `hestia pair`");
    }
    Ok(())
}
