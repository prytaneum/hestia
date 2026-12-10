//! Live views of one supervised process.

use anyhow::{bail, Result};
use client::{Client, ProcessEvent};

use crate::ui::{self, MonitorSample, View};

/// Stream a process's output until Ctrl-C; a stop ends it only when `one_session`.
pub async fn follow_logs(
    client: &Client,
    noun: &str,
    name: &str,
    key: &str,
    one_session: bool,
) -> Result<()> {
    ui::json::stream()?;
    let mut events = client.process().subscribe(key).await?;
    loop {
        tokio::select! {
            event = events.recv() => match event {
                Some(ProcessEvent::Output(line)) => ui::show(View::line(line.line))?,
                Some(ProcessEvent::Started(e)) => ui::show(View::note(format!(
                    "{noun} '{name}' started (pid {})",
                    e.pid
                )))?,
                Some(ProcessEvent::Exit(_)) => {
                    ui::show(View::note(format!("{noun} '{name}' stopped")))?;
                    if one_session {
                        return Ok(());
                    }
                }
                None => bail!("connection to the daemon lost"),
            },
            _ = tokio::signal::ctrl_c() => {
                return ui::show(View::note(format!("stopped following {noun} '{name}'")));
            }
        }
    }
}

/// Run the fullscreen resource monitor over one process, filtering the daemon's
/// metrics stream to it.
pub async fn monitor(client: &Client, process_id: String, title: String) -> Result<()> {
    let mut samples = client.process().subscribe_metrics().await?;
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let forward = tokio::spawn(async move {
        while let Some(batch) = samples.recv().await {
            let sample = batch
                .into_iter()
                .find(|m| m.id == process_id)
                .map(|m| MonitorSample {
                    cpu_pct: m.cpu_pct,
                    mem_bytes: m.mem_bytes,
                });
            if tx.send(sample).is_err() {
                break;
            }
        }
    });

    let result = tokio::task::spawn_blocking(move || ui::monitor(&title, rx)).await?;
    forward.abort();
    result
}
