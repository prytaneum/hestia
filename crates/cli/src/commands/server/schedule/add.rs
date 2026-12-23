use api::tasks::{Action, CreateTask, NewTask, Schedule};
use chrono::{NaiveTime, TimeDelta, Weekday, WeekdaySet};
use clap::{Args, ValueEnum};
use client::ClientError;

use super::local_zone;
use crate::app::App;
use crate::ui::{date, usage_error};

const DEFAULT_KEEP: u32 = 14;
const DEFAULT_WARNING: u32 = 5;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ActionKind {
    Backup,
    Restart,
    Stop,
    Start,
    Command,
}

#[derive(Debug, Args)]
#[command(
    after_help = "Times and cron expressions are in this computer's time zone.\n\n\
                  Example:\n  hestia server schedule add survival backup --at 04:00 --keep 7\n  \
                  hestia server schedule add survival restart --at 05:00 --on mon,thu\n  \
                  hestia server schedule add survival command --every 30m --command \"say Vote!\"\n  \
                  hestia server schedule add survival backup --cron \"0 4 1 * *\""
)]
pub struct Add {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(help = "What to do")]
    action: ActionKind,
    #[command(flatten)]
    timing: Timing,
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "DAYS",
        requires = "at",
        help = "Days to run on, such as mon,thu [default: every day]"
    )]
    on: Vec<Weekday>,
    #[arg(
        long,
        value_name = "COUNT",
        value_parser = clap::value_parser!(u32).range(1..),
        help = "Backups of this task to keep [default: 14]"
    )]
    keep: Option<u32>,
    #[arg(
        long,
        value_name = "MINUTES",
        help = "Minutes to warn players before a restart or stop, 0 for no warning [default: 5]"
    )]
    warn: Option<u32>,
    #[arg(
        long,
        value_name = "COMMAND",
        help = "Console command to run",
        required_if_eq("action", "command")
    )]
    command: Option<String>,
}

#[derive(Debug, Args)]
#[group(required = true, multiple = false)]
struct Timing {
    #[arg(long, value_name = "HH:MM", value_parser = time, help = "Time of day to run at")]
    at: Option<NaiveTime>,
    #[arg(
        long,
        value_name = "INTERVAL",
        value_parser = interval,
        help = "How often to run, such as 30m, 6h or 2d"
    )]
    every: Option<u32>,
    #[arg(
        long,
        value_name = "EXPRESSION",
        help = "Cron expression with 5 fields"
    )]
    cron: Option<String>,
}

pub async fn run(app: &App, args: Add) -> Result<(), ClientError> {
    let route = CreateTask {
        server: args.server.clone(),
    };
    let task = app.client()?.send(&route, &args.task()).await?;
    app.output.show(&task, |task| task.id)?;
    if let Some(next) = task.next {
        app.output.note(format_args!("Runs next at {}", date(next)));
    }
    Ok(())
}

impl Add {
    fn task(self) -> NewTask {
        let action = match self.action {
            ActionKind::Backup => Action::Backup {
                keep: self.keep.unwrap_or(DEFAULT_KEEP),
            },
            ActionKind::Restart => Action::Restart {
                warn_minutes: self.warn.unwrap_or(DEFAULT_WARNING),
            },
            ActionKind::Stop => Action::Stop {
                warn_minutes: self.warn.unwrap_or(DEFAULT_WARNING),
            },
            ActionKind::Start => Action::Start,
            ActionKind::Command => Action::Command {
                command: self.command.clone().unwrap_or_default(),
            },
        };
        let used = [
            (
                "--keep",
                self.keep.is_some(),
                matches!(action, Action::Backup { .. }),
            ),
            (
                "--warn",
                self.warn.is_some(),
                matches!(action, Action::Restart { .. } | Action::Stop { .. }),
            ),
            (
                "--command",
                self.command.is_some(),
                matches!(action, Action::Command { .. }),
            ),
        ];
        if let Some((flag, ..)) = used.iter().find(|(_, given, applies)| *given && !applies) {
            usage_error(format_args!("{flag} does not apply to this action"));
        }
        let schedule = match (self.timing.at, self.timing.every, self.timing.cron) {
            (Some(at), ..) => {
                let days = if self.on.is_empty() {
                    WeekdaySet::ALL.iter(Weekday::Mon).collect()
                } else {
                    self.on
                };
                Schedule::Weekly {
                    days,
                    time: at,
                    zone: local_zone(),
                }
            }
            (None, Some(minutes), _) => Schedule::Interval { minutes },
            (None, None, expression) => Schedule::Cron {
                expression: expression.unwrap_or_default(),
                zone: local_zone(),
            },
        };
        NewTask { action, schedule }
    }
}

fn time(raw: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(raw, "%H:%M")
        .map_err(|_| "expected a time of day such as 04:00 or 18:30".to_owned())
}

fn interval(raw: &str) -> Result<u32, String> {
    humantime::parse_duration(raw)
        .ok()
        .and_then(|every| TimeDelta::from_std(every).ok())
        .and_then(|every| u32::try_from(every.num_minutes()).ok())
        .filter(|minutes| *minutes > 0)
        .ok_or_else(|| "expected an interval such as 30m, 6h or 2d".to_owned())
}
