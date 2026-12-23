mod add;

use api::tasks::{Action, ListTasks, RemoveTask, RunTask, Schedule, TaskUpdate, UpdateTask};
use chrono::{TimeDelta, Weekday, WeekdaySet};
use chrono_tz::Tz;
use clap::Subcommand;
use client::{Client, ClientError};

use self::add::Add;
use crate::app::App;
use crate::ui::{Confirm, Table, date};

#[derive(Debug, Subcommand)]
pub enum ScheduleCommand {
    #[command(visible_alias = "list", about = "List a server's scheduled tasks")]
    Ls {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Schedule a task and print its id")]
    Add(Add),
    #[command(about = "Run a scheduled task now, without warning players")]
    Run {
        #[arg(help = "Task id")]
        task: String,
    },
    #[command(about = "Turn a scheduled task on")]
    Enable {
        #[arg(help = "Task id")]
        task: String,
    },
    #[command(about = "Turn a scheduled task off, keeping it")]
    Disable {
        #[arg(help = "Task id")]
        task: String,
    },
    #[command(visible_alias = "remove", about = "Remove a scheduled task")]
    Rm {
        #[arg(help = "Task id")]
        task: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl ScheduleCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        match self {
            Self::Ls { server } => list(app, &client, server).await,
            Self::Add(args) => add::run(app, args).await,
            Self::Run { task } => {
                client.send(&RunTask { task }, &()).await?;
                app.output.note("Started the task");
                Ok(())
            }
            Self::Enable { task } => toggle(app, &client, task, true).await,
            Self::Disable { task } => toggle(app, &client, task, false).await,
            Self::Rm { task, confirm } => {
                confirm.ask("Remove this scheduled task?");
                client.send(&RemoveTask { task }, &()).await?;
                app.output.note("Removed the task");
                Ok(())
            }
        }
    }
}

async fn list(app: &App, client: &Client, server: String) -> Result<(), ClientError> {
    let tasks = client.send(&ListTasks { server }, &()).await?;
    app.output.show(&tasks, |tasks| {
        Table::new(
            ["ID", "ACTION", "SCHEDULE", "NEXT", "LAST"],
            tasks.iter().map(|task| {
                [
                    task.id.to_string(),
                    describe_action(&task.action),
                    describe_schedule(&task.schedule),
                    if task.running {
                        "running".to_owned()
                    } else if task.enabled {
                        task.next.map_or_else(|| "-".to_owned(), date)
                    } else {
                        "off".to_owned()
                    },
                    task.last.as_ref().map_or_else(
                        || "-".to_owned(),
                        |run| match &run.error {
                            Some(error) => {
                                format!("{} failed: {}", date(run.at), error.detail)
                            }
                            None => date(run.at),
                        },
                    ),
                ]
            }),
        )
    })?;
    if tasks.is_empty() {
        app.output
            .note("Nothing scheduled, add a task with `hestia server schedule add`");
    }
    Ok(())
}

async fn toggle(
    app: &App,
    client: &Client,
    task: String,
    enabled: bool,
) -> Result<(), ClientError> {
    let update = TaskUpdate {
        enabled: Some(enabled),
        ..TaskUpdate::default()
    };
    client.send(&UpdateTask { task }, &update).await?;
    app.output.note(if enabled {
        "Turned the task on"
    } else {
        "Turned the task off"
    });
    Ok(())
}

fn describe_action(action: &Action) -> String {
    match action {
        Action::Backup { keep } => format!("backup, keep {keep}"),
        Action::Restart { warn_minutes: 0 } => "restart".to_owned(),
        Action::Stop { warn_minutes: 0 } => "stop".to_owned(),
        Action::Restart { warn_minutes } => format!("restart, warn {warn_minutes}m before"),
        Action::Stop { warn_minutes } => format!("stop, warn {warn_minutes}m before"),
        Action::Start => "start".to_owned(),
        Action::Command { command } => format!("command: {command}"),
    }
}

fn describe_schedule(schedule: &Schedule) -> String {
    match schedule {
        Schedule::Weekly { days, time, zone } => {
            let days = if days.len() == usize::from(WeekdaySet::ALL.len()) {
                "every day".to_owned()
            } else {
                days.iter()
                    .map(Weekday::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            format!("{days} at {}{}", time.format("%H:%M"), foreign(*zone))
        }
        Schedule::Interval { minutes } => format!(
            "every {}",
            humantime::format_duration(
                TimeDelta::minutes(i64::from(*minutes))
                    .to_std()
                    .unwrap_or_default()
            )
        ),
        Schedule::Cron { expression, zone } => format!("cron {expression}{}", foreign(*zone)),
    }
}

fn foreign(zone: Tz) -> String {
    if zone == local_zone() {
        String::new()
    } else {
        format!(" ({zone})")
    }
}

fn local_zone() -> Tz {
    let named = |zone: String| zone.trim_start_matches(':').parse().ok();
    std::env::var("TZ")
        .ok()
        .filter(|_| cfg!(unix))
        .and_then(named)
        .or_else(|| iana_time_zone::get_timezone().ok().and_then(named))
        .unwrap_or(Tz::UTC)
}
