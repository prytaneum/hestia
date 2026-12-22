use std::io::{IsTerminal, stdout};

use api::servers::GetServer;
use api::stats::{Capacity, ServerStats, Stats, WatchStats};
use clap::Args;
use client::ClientError;

use crate::app::App;
use crate::ui::{Table, bytes, share};

const UNKNOWN: &str = "--";

#[derive(Debug, Args)]
pub struct StatsArgs {
    #[arg(
        value_name = "SERVER",
        help = "Server names or ids, omit to show every running server"
    )]
    servers: Vec<String>,
    #[arg(short, long, help = "Show stopped servers too")]
    all: bool,
    #[arg(long, help = "Print the current usage once instead of updating it")]
    no_stream: bool,
}

pub async fn run(app: &App, args: StatsArgs) -> Result<(), ClientError> {
    let client = app.client()?;
    let mut chosen = Vec::new();
    for server in args.servers {
        chosen.push(client.send(&GetServer { server }, &()).await?.id);
    }
    let mut samples = client.open(&WatchStats {}).await?;
    let redraw = stdout().is_terminal();
    loop {
        let mut stats = samples.next().await?;
        stats.servers.retain(|server| {
            if chosen.is_empty() {
                args.all || server.usage.is_some()
            } else {
                chosen.contains(&server.id)
            }
        });
        if args.no_stream {
            return app.output.show(&stats, describe);
        }
        if !app.output.live(&stats, redraw, describe)? {
            return Ok(());
        }
    }
}

fn describe(stats: &Stats) -> String {
    let machine = &stats.machine;
    format!(
        "CPU:    {:.1}% of {} cores\nMemory: {}\nDisk:   {}\n\n{}",
        machine.cpu,
        machine.cores,
        capacity(machine.memory),
        machine.disk.map_or_else(|| UNKNOWN.to_owned(), capacity),
        Table::new(
            [
                "NAME",
                "CPU %",
                "MEM USAGE / MAX",
                "MEM %",
                "BLOCK I/O",
                "ID"
            ],
            stats.servers.iter().map(row),
        )
    )
}

fn row(server: &ServerStats) -> [String; 6] {
    let unknown = || UNKNOWN.to_owned();
    let (cpu, memory, part, io) = match &server.usage {
        Some(usage) => (
            format!("{:.1}%", usage.cpu),
            format!(
                "{} / {}",
                bytes(usage.memory),
                usage.memory_max.map_or_else(unknown, bytes)
            ),
            usage
                .memory_max
                .map_or_else(unknown, |max| share(usage.memory, max)),
            format!(
                "{} / {}",
                bytes(usage.block_read),
                bytes(usage.block_written)
            ),
        ),
        None => (unknown(), unknown(), unknown(), unknown()),
    };
    [
        server.name.clone(),
        cpu,
        memory,
        part,
        io,
        server.id.to_string(),
    ]
}

fn capacity(Capacity { used, total }: Capacity) -> String {
    format!(
        "{} / {} ({})",
        bytes(used),
        bytes(total),
        share(used, total)
    )
}
