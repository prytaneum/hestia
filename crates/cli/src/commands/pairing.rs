use api::pairing::CreatePairing;
use client::{Client, ClientError};

const SECONDS_PER_MINUTE: u64 = 60;

pub async fn pair(client: &Client) -> Result<(), ClientError> {
    let pairing = client.send(&CreatePairing {}, &()).await?;
    println!("{}", pairing.token);
    eprintln!();
    eprintln!(
        "Single use, expires in {} minutes. On the client, run:",
        pairing.expires_in_secs / SECONDS_PER_MINUTE
    );
    eprintln!(
        "  hestia context add <name> tcp://<this-host>:{} --token {}",
        pairing.port, pairing.token
    );
    Ok(())
}
