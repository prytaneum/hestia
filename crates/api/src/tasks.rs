use chrono::{DateTime, NaiveTime, Utc, Weekday};
use chrono_tz::Tz;
use common::error::ErrorPayload;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::protocol::{Data, Method, Route};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Task {
    pub id: Uuid,
    pub action: Action,
    pub schedule: Schedule,
    pub enabled: bool,
    pub running: bool,
    pub next: Option<DateTime<Utc>>,
    pub last: Option<TaskRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Action {
    Backup { keep: u32 },
    Restart { warn_minutes: u32 },
    Stop { warn_minutes: u32 },
    Start,
    Command { command: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Schedule {
    Weekly {
        #[ts(type = "Array<'Mon' | 'Tue' | 'Wed' | 'Thu' | 'Fri' | 'Sat' | 'Sun'>")]
        days: Vec<Weekday>,
        time: NaiveTime,
        #[ts(type = "string")]
        zone: Tz,
    },
    Interval {
        minutes: u32,
    },
    Cron {
        expression: String,
        #[ts(type = "string")]
        zone: Tz,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct TaskRun {
    pub at: DateTime<Utc>,
    pub error: Option<ErrorPayload>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListTasks {
    pub server: String,
}

impl Route for ListTasks {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/tasks";
    type Body = ();
    type Response = Data<Vec<Task>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CreateTask {
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct NewTask {
    pub action: Action,
    pub schedule: Schedule,
}

impl Route for CreateTask {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/tasks";
    type Body = NewTask;
    type Response = Data<Task>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct UpdateTask {
    pub task: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
pub struct TaskUpdate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

impl Route for UpdateTask {
    const METHOD: Method = Method::Patch;
    const PATH: &'static str = "/v1/tasks/{task}";
    type Body = TaskUpdate;
    type Response = Data<Task>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveTask {
    pub task: String,
}

impl Route for RemoveTask {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/tasks/{task}";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RunTask {
    pub task: String,
}

impl Route for RunTask {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/tasks/{task}/run";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct PreviewSchedule {}

impl Route for PreviewSchedule {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/schedules/preview";
    type Body = Schedule;
    type Response = Data<Vec<DateTime<Utc>>>;
}
