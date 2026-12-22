use api::servers::{CreateServer, NewServer};
use client::{Client, ClientError};

use crate::args::ServerCommand;

pub async fn servers(client: &Client, command: ServerCommand) -> Result<(), ClientError> {
    match command {
        ServerCommand::Create {
            name,
            software,
            game_version,
        } => {
            let server = client
                .send(
                    &CreateServer {},
                    &NewServer {
                        name,
                        software,
                        game_version,
                    },
                )
                .await?;
            println!("{}", server.id);
            Ok(())
        }
    }
}
