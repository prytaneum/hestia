mod args;
mod commands;

use std::process::ExitCode;

use api::protocol::Endpoint;
use clap::Parser;
use client::{Client, ClientError, Context, ContextStore};

use args::{Cli, Command};

const HOST_CONTEXT: &str = "--host";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> Result<(), ClientError> {
    let store = ContextStore::user()?;
    let target = Target {
        store: &store,
        context: cli.context,
        host: cli.host,
    };
    match cli.command {
        Command::Version => commands::version(&target).await,
        Command::Pair => commands::pair(&target.client()?).await,
        Command::Context(command) => commands::context(&store, command).await,
        Command::Client(command) => commands::clients(&target.client()?, command).await,
        Command::Server(command) => commands::servers(&target.client()?, command).await,
        Command::Daemon(command) => commands::daemon(&store, command).await,
    }
}

pub struct Target<'a> {
    pub store: &'a ContextStore,
    pub context: Option<String>,
    pub host: Option<Endpoint>,
}

impl Target<'_> {
    pub fn context(&self) -> Result<Context, ClientError> {
        if let Some(endpoint) = &self.host {
            return Ok(Context::adhoc(HOST_CONTEXT.to_owned(), endpoint.clone()));
        }
        match &self.context {
            Some(name) => self.store.get(name),
            None => self.store.get(&self.store.current()?),
        }
    }

    pub fn client(&self) -> Result<Client, ClientError> {
        Client::new(&self.context()?)
    }
}
