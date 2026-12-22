use api::pairing::JoinToken;
use api::protocol::Endpoint;
use clap::Args;
use client::{Client, ClientError, Context, DEFAULT_CONTEXT, LocalDaemon};

use crate::app::App;

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia context add home tcp://192.168.1.10:7420 --token <TOKEN>"
)]
pub struct Add {
    #[arg(help = "Name of the new context")]
    name: String,
    #[arg(help = "Daemon endpoint: tcp://host[:port], unix://path or npipe://name")]
    endpoint: Endpoint,
    #[arg(long, help = "Join token from `hestia pair`, required for tcp")]
    token: Option<JoinToken>,
    #[arg(
        long,
        value_name = "NAME",
        help = "Name the daemon lists this client under [default: hostname]"
    )]
    client_name: Option<String>,
}

pub async fn run(app: &App, args: Add) -> Result<(), ClientError> {
    let Add {
        name,
        endpoint,
        token,
        client_name,
    } = args;
    if app.store.contains(&name)? {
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
    app.store.add(&Context {
        name: name.clone(),
        endpoint,
        credentials,
    })?;
    if app.store.current()? == DEFAULT_CONTEXT && !LocalDaemon::is_installed() {
        app.store.set_current(&name)?;
        app.output
            .note(format_args!("Added context {name} and switched to it"));
    } else {
        app.output.note(format_args!(
            "Added context {name}, switch to it with `hestia context use {name}`"
        ));
    }
    Ok(())
}

fn hostname() -> String {
    let found = if cfg!(windows) {
        std::env::var("COMPUTERNAME").ok()
    } else {
        std::fs::read_to_string("/proc/sys/kernel/hostname")
            .ok()
            .or_else(|| std::env::var("HOSTNAME").ok())
    };
    found
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "hestia".to_owned())
}
