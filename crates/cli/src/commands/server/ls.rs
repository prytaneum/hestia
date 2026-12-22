use api::servers::ListServers;
use client::ClientError;

use super::{game_port, software, state};
use crate::app::App;
use crate::ui::{Table, date};

pub async fn run(app: &App) -> Result<(), ClientError> {
    let servers = app.list(ListServers).await?;
    app.output.show(&servers, |servers| {
        Table::new(
            [
                "NAME", "STATUS", "SOFTWARE", "VERSION", "PORT", "CREATED", "ID",
            ],
            servers.iter().map(|server| {
                [
                    server.name.clone(),
                    state(&server.status).to_owned(),
                    software(server),
                    server.game_version.clone(),
                    game_port(server),
                    date(server.created_at),
                    server.id.to_string(),
                ]
            }),
        )
    })?;
    if servers.is_empty() {
        app.output.note(
            "No servers yet, create one with `hestia server create <name> --game-version <version>`",
        );
    }
    Ok(())
}
