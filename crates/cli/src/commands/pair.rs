use api::pairing::CreatePairing;
use client::ClientError;

use crate::app::App;

const SECONDS_PER_MINUTE: u64 = 60;

pub async fn run(app: &App) -> Result<(), ClientError> {
    let pairing = app.client()?.send(&CreatePairing {}, &()).await?;
    app.output.show(&pairing, |pairing| pairing.token.clone())?;
    app.output.note(format_args!(
        "\nSingle use, expires in {} minutes. On the client, run:\n  \
         hestia context add <name> tcp://<this-host>:{} --token {}",
        pairing.expires_in_secs / SECONDS_PER_MINUTE,
        pairing.port,
        pairing.token
    ));
    Ok(())
}
