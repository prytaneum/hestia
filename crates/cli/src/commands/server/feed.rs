use api::servers::{ConsoleEvent, Logs, OpenConsole};
use client::{Client, ClientError, Connection};

pub struct Feed {
    connection: Connection<OpenConsole>,
}

impl Feed {
    pub async fn open(client: &Client, server: &str, tail: u32) -> Result<Self, ClientError> {
        let route = OpenConsole {
            server: server.to_owned(),
            after: None,
            tail: Some(tail),
        };
        Ok(Self {
            connection: client.open(&route).await?,
        })
    }

    pub async fn next(&mut self) -> Result<Logs, ClientError> {
        loop {
            match self.connection.next().await? {
                ConsoleEvent::Logs(logs) => return Ok(logs),
                ConsoleEvent::Rejected { error } => {
                    return Err(ClientError::Daemon { payload: error });
                }
                ConsoleEvent::Sent(_) | ConsoleEvent::Suggestions { .. } => {}
            }
        }
    }
}
