use api::clients::{ListClients, RevokeClient};
use clap::Args;
use client::ClientError;

use crate::app::App;
use crate::ui::{Confirm, usage_error};

#[derive(Debug, Args)]
pub struct Rm {
    #[arg(help = "Client name or id, as shown by `hestia client ls`")]
    client: String,
    #[command(flatten)]
    confirm: Confirm,
}

pub async fn run(app: &App, args: Rm) -> Result<(), ClientError> {
    let wanted = args.client;
    let mut found = app.list(ListClients).await?;
    if found.iter().any(|client| client.id == wanted) {
        found.retain(|client| client.id == wanted);
    } else {
        found.retain(|client| client.name == wanted);
    }
    let (id, label) = match found.as_slice() {
        [] => {
            return app.client()?.send(&RevokeClient { id: wanted }, &()).await;
        }
        [client] => (
            client.id.clone(),
            format!("{} ({})", client.name, client.id),
        ),
        clients => {
            let ids: Vec<&str> = clients.iter().map(|client| client.id.as_str()).collect();
            usage_error(format_args!(
                "several clients are named {wanted}, use an id: {}",
                ids.join(", ")
            ));
        }
    };
    args.confirm.ask(format_args!(
        "Revoke {label}? It must pair again to reconnect."
    ));
    app.client()?.send(&RevokeClient { id }, &()).await?;
    app.output.note(format_args!("Revoked {label}"));
    Ok(())
}
