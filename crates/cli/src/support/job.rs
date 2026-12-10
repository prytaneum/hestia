use std::future::Future;

use client::{Client, IpcError};

/// Run a daemon job, turning Ctrl-C into a cancellation request.
///
/// The daemon never cancels a job because its client vanished, so the client has
/// to ask. The job is still awaited, so the command ends on the daemon's answer;
/// a second Ctrl-C stops waiting.
pub async fn cancellable<T>(
    client: &Client,
    id: &str,
    job: impl Future<Output = Result<T, IpcError>>,
) -> Result<T, IpcError> {
    tokio::pin!(job);
    let mut asked = false;
    loop {
        tokio::select! {
            outcome = &mut job => return outcome,
            _ = tokio::signal::ctrl_c() => {
                if asked {
                    return Err(IpcError::Cancelled);
                }
                asked = true;
                let _ = client.jobs().cancel(id).await;
            }
        }
    }
}
