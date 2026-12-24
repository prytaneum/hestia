use api::servers::{ListLogFiles, LogKind, ReadLogFile};
use clap::Args;
use client::{Client, ClientError};

use super::feed::Feed;
use super::is_over;
use crate::app::App;
use crate::ui::{Table, bytes, date, log_line};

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
    #[arg(
        long,
        conflicts_with_all = ["tail", "follow", "file"],
        help = "List past logs and crash reports instead"
    )]
    past: bool,
    #[arg(
        long,
        value_name = "PATH",
        conflicts_with_all = ["tail", "follow"],
        help = "Show a past log or crash report, one of those --past lists"
    )]
    file: Option<String>,
}

pub async fn run(app: &App, args: Logs) -> Result<(), ClientError> {
    let client = app.client()?;
    if args.past {
        return past(app, &client, args.server).await;
    }
    if let Some(path) = args.file {
        let route = ReadLogFile {
            server: args.server,
            path,
        };
        let log = client.send(&route, &()).await?;
        if log.truncated {
            app.output.note("Only the end of this log is shown");
        }
        return app.output.show(&log, |log| {
            let lines: Vec<_> = log.lines.iter().map(|line| line.text.as_str()).collect();
            lines.join("\n")
        });
    }
    let mut feed = Feed::open(&client, &args.server, args.tail).await?;
    let mut logs = feed.next().await?;
    if logs.next == 0 {
        app.output.note(
            "No output since hestiad started, list older logs with `hestia server logs --past`",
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

async fn past(app: &App, client: &Client, server: String) -> Result<(), ClientError> {
    let files = client.send(&ListLogFiles { server }, &()).await?;
    app.output.show(&files, |files| {
        Table::new(
            ["STARTED", "KIND", "SIZE", "FILE", "CAUSE"],
            files.iter().map(|file| {
                [
                    date(file.at),
                    match file.kind {
                        LogKind::Log => "log",
                        LogKind::Crash => "crash",
                    }
                    .to_owned(),
                    bytes(file.size),
                    file.path.clone(),
                    file.cause.clone().unwrap_or_default(),
                ]
            }),
        )
    })
}
