use api::system::{API_VERSION, GetVersion, Version};
use client::{Client, ClientError};

use crate::Target;

pub async fn version(target: &Target<'_>) -> Result<(), ClientError> {
    let context = target.context()?;
    let client = Client::new(&context)?;
    println!(
        "Client:  {}",
        describe(&Version::current(env!("CARGO_PKG_VERSION")))
    );
    println!("Context: {} ({})", context.name, context.endpoint);
    let daemon = client.send(&GetVersion {}, &()).await?;
    println!("Daemon:  {}", describe(&daemon));
    if daemon.api_version != API_VERSION {
        eprintln!(
            "warning: daemon speaks api {}, this client speaks api {API_VERSION}",
            daemon.api_version
        );
    }
    Ok(())
}

fn describe(version: &Version) -> String {
    format!(
        "{} (api {}, {}/{})",
        version.version, version.api_version, version.os, version.arch
    )
}
