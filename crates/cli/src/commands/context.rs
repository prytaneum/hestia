use api::protocol::Endpoint;
use client::{Client, ClientError, Context, ContextStore};

use crate::args::ContextCommand;

pub async fn context(store: &ContextStore, command: ContextCommand) -> Result<(), ClientError> {
    match command {
        ContextCommand::Ls => list(store),
        ContextCommand::Add {
            name,
            endpoint,
            token,
            client_name,
        } => {
            if store.contains(&name)? {
                return Err(ClientError::ContextExists(name));
            }
            let credentials = match (&endpoint, token) {
                (Endpoint::Tcp { .. }, Some(token)) => {
                    let client_name = client_name.unwrap_or_else(hostname);
                    Some(Client::join(endpoint.clone(), &token, &client_name).await?)
                }
                (Endpoint::Tcp { .. }, None) => {
                    return Err(ClientError::NotPaired(endpoint.to_string()));
                }
                (_, Some(_)) => return Err(ClientError::NotTcp(endpoint.to_string())),
                (_, None) => None,
            };
            let paired = credentials.is_some();
            store.add(&Context {
                name: name.clone(),
                endpoint,
                credentials,
            })?;
            println!(
                "Added context {name}{}",
                if paired { " (paired)" } else { "" }
            );
            Ok(())
        }
        ContextCommand::Use { name } => {
            store.get(&name)?;
            store.set_current(&name)?;
            println!("Current context is now {name}");
            Ok(())
        }
        ContextCommand::Rm { name } => {
            store.remove(&name)?;
            println!("Removed context {name}");
            Ok(())
        }
    }
}

fn list(store: &ContextStore) -> Result<(), ClientError> {
    let current = store.current()?;
    let contexts = store.list()?;
    let width = contexts
        .iter()
        .map(|context| context.name.len())
        .max()
        .unwrap_or_default()
        .max("NAME".len());
    println!("  {:width$}  ENDPOINT", "NAME");
    for context in contexts {
        let marker = if context.name == current { '*' } else { ' ' };
        println!("{marker} {:width$}  {}", context.name, context.endpoint);
    }
    Ok(())
}

const FALLBACK: &str = "hestia";
const LINUX_HOSTNAME: &str = "/proc/sys/kernel/hostname";

fn hostname() -> String {
    let found = if cfg!(windows) {
        std::env::var("COMPUTERNAME").ok()
    } else {
        std::fs::read_to_string(LINUX_HOSTNAME)
            .ok()
            .or_else(|| std::env::var("HOSTNAME").ok())
    };
    found
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| FALLBACK.to_owned())
}
