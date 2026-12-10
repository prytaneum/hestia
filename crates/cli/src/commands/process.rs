//! `hestia process …`: everything the daemon supervises, keyed the way the
//! supervisor keys it.

use anyhow::Result;
use clap::Subcommand;
use client::proto::entry::{ProcessInfo, ProcessState};

use crate::exit::ExitStatus;
use crate::support::cells::age_cell;
use crate::support::daemon::connect;
use crate::ui::{self, Cell, View};

#[derive(Subcommand)]
pub enum ProcessCmd {
    /// Everything the daemon is supervising
    #[command(visible_alias = "ls")]
    List,
    /// One process by its supervisor id (see `list`)
    Status {
        /// Supervisor id, e.g. `server-<id>` or `instance-<id>_1`
        id: String,
    },
    /// A process's captured output
    Logs {
        /// Supervisor id (see `list`)
        id: String,
        #[arg(short = 'n', long = "tail", help = "Only the last N lines")]
        tail: Option<usize>,
    },
    /// Stop a supervised process (SIGTERM, then a hard kill)
    Stop {
        /// Supervisor id (see `list`)
        id: String,
    },
}

pub async fn run(cmd: ProcessCmd) -> Result<ExitStatus> {
    match cmd {
        ProcessCmd::Status { id } => status(&id).await,
        ProcessCmd::List => list().await.map(|()| ExitStatus::Active),
        ProcessCmd::Logs { id, tail } => logs(&id, tail).await.map(|()| ExitStatus::Active),
        ProcessCmd::Stop { id } => stop(&id).await.map(|()| ExitStatus::Active),
    }
}

async fn list() -> Result<()> {
    let client = connect().await?;
    let processes = client.process().list().await?;
    if processes.is_empty() {
        return ui::show(View::empty("nothing is being supervised"));
    }
    let rows = processes
        .iter()
        .map(|p| {
            vec![
                p.id.clone().into(),
                state_cell(p),
                Cell::count(p.pid),
                p.program.clone().into(),
            ]
        })
        .collect();
    ui::show(View::table(
        "Supervised processes",
        ["ID", "STATE", "PID", "PROGRAM"],
        rows,
    ))
}

async fn status(id: &str) -> Result<ExitStatus> {
    let client = connect().await?;
    let info = client.process().status(id).await?;
    ui::show(View::detail([
        ("id", Cell::from(info.id.clone())),
        ("state", state_cell(&info)),
        ("pid", Cell::count(info.pid)),
        ("program", Cell::from(info.program.clone())),
        ("args", Cell::list(info.args.join(" "), &info.args)),
        ("started", age_cell(info.started_unix)),
    ]))?;
    Ok(ExitStatus::running(info.state == ProcessState::Running))
}

async fn logs(id: &str, tail: Option<usize>) -> Result<()> {
    let client = connect().await?;
    let lines = client.process().logs(id, tail).await?;
    if lines.is_empty() {
        return ui::show(View::note("no output captured"));
    }
    for line in lines {
        ui::show(View::line(line.line))?;
    }
    Ok(())
}

async fn stop(id: &str) -> Result<()> {
    let client = connect().await?;
    client.process().stop(id).await?;
    ui::show(View::line(format!("process '{id}' stopping")))
}

/// An adopted process reports no exit code.
fn state_cell(info: &ProcessInfo) -> Cell {
    let state = info.state.to_string();
    let text = match info.exit_code {
        Some(code) if info.state != ProcessState::Running => format!("{state} ({code})"),
        _ => state,
    };
    Cell::token(text, &info.state)
}
