use chrono::{DateTime, NaiveTime, SubsecRound, TimeDelta, Utc, Weekday};
use chrono_tz::Tz;
use croner::Cron;
use croner::parser::{CronParser, Seconds, Year};
use serde::{Deserialize, Serialize};

use super::ServerError;

const PREVIEWED: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Schedule {
    Weekly {
        days: Vec<Weekday>,
        time: NaiveTime,
        zone: Tz,
    },
    Interval {
        minutes: u32,
    },
    Cron {
        expression: String,
        zone: Tz,
    },
}

impl Schedule {
    pub fn preview(&self) -> Result<Vec<DateTime<Utc>>, ServerError> {
        self.validate()?;
        let times = std::iter::successors(self.next(Utc::now()), |previous| self.next(*previous));
        Ok(times.take(PREVIEWED).collect())
    }

    pub(super) fn validate(&self) -> Result<(), ServerError> {
        let invalid = |reason: &str| Err(ServerError::InvalidSchedule(reason.to_owned()));
        match self {
            Self::Weekly { days, .. } if days.is_empty() => invalid("choose at least one day"),
            Self::Interval { minutes: 0 } => invalid("the interval must be at least a minute"),
            Self::Cron { expression, zone } => {
                parse(expression)?;
                if occurrence(expression, *zone, Utc::now()).is_none() {
                    return invalid("it never runs");
                }
                Ok(())
            }
            Self::Weekly { .. } | Self::Interval { .. } => Ok(()),
        }
    }

    pub(super) fn next(&self, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
        match self {
            Self::Weekly { days, time, zone } => {
                let days: Vec<_> = days.iter().map(Weekday::to_string).collect();
                let expression = format!("{} * * {}", time.format("%-M %-H"), days.join(","));
                occurrence(&expression, *zone, after)
            }
            Self::Interval { minutes } => after
                .checked_add_signed(TimeDelta::minutes(i64::from(*minutes)))
                .map(|at| at.trunc_subsecs(0)),
            Self::Cron { expression, zone } => occurrence(expression, *zone, after),
        }
    }
}

fn occurrence(expression: &str, zone: Tz, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
    parse(expression)
        .ok()?
        .find_next_occurrence(&after.with_timezone(&zone), false)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

fn parse(expression: &str) -> Result<Cron, ServerError> {
    CronParser::builder()
        .seconds(Seconds::Disallowed)
        .year(Year::Disallowed)
        .build()
        .parse(expression)
        .map_err(|error| ServerError::InvalidSchedule(error.to_string()))
}
