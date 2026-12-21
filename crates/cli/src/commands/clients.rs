use api::clients::{ListClients, RevokeClient};
use client::{Client, ClientError};

use crate::args::ClientCommand;

const ID_HEADER: &str = "ID";
const NAME_HEADER: &str = "NAME";

pub async fn clients(client: &Client, command: ClientCommand) -> Result<(), ClientError> {
    match command {
        ClientCommand::Ls => {
            let clients = client.send(&ListClients, &()).await?;
            let id_width = column(clients.iter().map(|paired| paired.id.len()), ID_HEADER);
            let name_width = column(
                clients.iter().map(|paired| paired.name.chars().count()),
                NAME_HEADER,
            );
            println!("{ID_HEADER:id_width$}  {NAME_HEADER:name_width$}  PAIRED");
            for paired in clients {
                println!(
                    "{:id_width$}  {:name_width$}  {}",
                    paired.id,
                    paired.name,
                    paired.paired_at.format("%Y-%m-%d %H:%M UTC")
                );
            }
            Ok(())
        }
        ClientCommand::Rm { id } => {
            client.send(&RevokeClient { id: id.clone() }, &()).await?;
            println!("Revoked client {id}");
            Ok(())
        }
    }
}

fn column(widths: impl Iterator<Item = usize>, header: &str) -> usize {
    widths.max().unwrap_or_default().max(header.len())
}
