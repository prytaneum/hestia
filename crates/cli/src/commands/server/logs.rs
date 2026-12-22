use clap::Args;
use client::ClientError;

use super::feed::Feed;
use super::is_over;
use crate::app::App;
use crate::ui::log_line;

#[derive(Debug, Args)]
pub struct Logs {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(
        short = 'n',
        long,
        value_name = "LINES",
        default_value_t = 100,
        help = "Number of recent lines to show"
    )]
    tail: u32,
    #[arg(short, long, help = "Keep printing new lines until the server stops")]
    follow: bool,
}

pub async fn run(app: &App, args: Logs) -> Result<(), ClientError> {
    let client = app.client()?;
    let mut feed = Feed::open(&client, &args.server, args.tail).await?;
    let mut logs = feed.next().await?;
    if logs.next == 0 {
        app.output.note(
            "No output since hestiad started, older logs are in the server's own logs folder",
        );
    }
    loop {
        for line in &logs.lines {
            app.output.line(line, log_line)?;
        }
        if !args.follow || is_over(&logs.status) {
            return Ok(());
        }
        logs = feed.next().await?;
    }
}
