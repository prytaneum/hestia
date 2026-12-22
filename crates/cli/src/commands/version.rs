use api::system::{API_VERSION, GetVersion, Version};
use client::{Client, ClientError};
use serde::Serialize;

use crate::app::App;

#[derive(Serialize)]
struct Versions {
    client: Version,
    context: String,
    endpoint: String,
    daemon: Option<Version>,
}

pub async fn run(app: &App) -> Result<(), ClientError> {
    let context = app.context()?;
    let answer = Client::new(&context)?.send(&GetVersion {}, &()).await;
    let (daemon, failure) = match answer {
        Ok(daemon) => (Some(daemon), None),
        Err(error) => (None, Some(error)),
    };
    let versions = Versions {
        client: Version::current(env!("CARGO_PKG_VERSION")),
        context: context.name,
        endpoint: context.endpoint.to_string(),
        daemon,
    };
    app.output.show(&versions, |versions| {
        let daemon = versions.daemon.as_ref();
        format!(
            "Client:  {}\nContext: {} ({})\nDaemon:  {}",
            describe(&versions.client),
            versions.context,
            versions.endpoint,
            daemon.map_or_else(|| "unavailable".to_owned(), describe)
        )
    })?;
    if let Some(daemon) = &versions.daemon
        && daemon.api_version != API_VERSION
    {
        app.output.note(format_args!(
            "warning: daemon speaks api {}, this client speaks api {API_VERSION}",
            daemon.api_version
        ));
    }
    failure.map_or(Ok(()), Err)
}

fn describe(version: &Version) -> String {
    format!(
        "{} (api {}, {}/{})",
        version.version, version.api_version, version.os, version.arch
    )
}
