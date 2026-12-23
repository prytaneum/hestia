use api::tasks::{
    Action, CreateTask, ListTasks, NewTask, PreviewSchedule, RemoveTask, RunTask, Schedule, Task,
    TaskRun, TaskUpdate, UpdateTask,
};
use chrono::{DateTime, Utc};
use minecraft::server as domain;

use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes
        .add(Access::Paired, list)
        .add(Access::Paired, create)
        .add(Access::Paired, update)
        .add(Access::Paired, remove)
        .add(Access::Paired, run)
        .add(Access::Paired, preview);
}

async fn list(ctx: Ctx, ListTasks { server }: ListTasks, (): ()) -> Result<Vec<Task>, ApiError> {
    let tasks = ctx.state.servers().tasks(&server).await?;
    Ok(tasks.into_iter().map(wire).collect())
}

async fn create(
    ctx: Ctx,
    CreateTask { server }: CreateTask,
    NewTask { action, schedule }: NewTask,
) -> Result<Task, ApiError> {
    let servers = ctx.state.servers();
    let task = servers
        .create_task(&server, domain_action(action), domain_schedule(schedule))
        .await?;
    Ok(wire(task))
}

async fn update(
    ctx: Ctx,
    UpdateTask { task }: UpdateTask,
    update: TaskUpdate,
) -> Result<Task, ApiError> {
    let update = domain::TaskUpdate {
        action: update.action.map(domain_action),
        schedule: update.schedule.map(domain_schedule),
        enabled: update.enabled,
    };
    Ok(wire(ctx.state.servers().update_task(&task, update).await?))
}

async fn remove(ctx: Ctx, RemoveTask { task }: RemoveTask, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().remove_task(&task).await?)
}

async fn run(ctx: Ctx, RunTask { task }: RunTask, (): ()) -> Result<(), ApiError> {
    Ok(ctx.state.servers().run_task(&task).await?)
}

async fn preview(
    _: Ctx,
    _: PreviewSchedule,
    schedule: Schedule,
) -> Result<Vec<DateTime<Utc>>, ApiError> {
    Ok(domain_schedule(schedule).preview()?)
}

fn wire(task: domain::Task) -> Task {
    Task {
        id: task.id,
        action: match task.action {
            domain::Action::Backup { keep } => Action::Backup { keep },
            domain::Action::Restart { warn_minutes } => Action::Restart { warn_minutes },
            domain::Action::Stop { warn_minutes } => Action::Stop { warn_minutes },
            domain::Action::Start => Action::Start,
            domain::Action::Command { command } => Action::Command { command },
        },
        schedule: match task.schedule {
            domain::Schedule::Weekly { days, time, zone } => Schedule::Weekly { days, time, zone },
            domain::Schedule::Interval { minutes } => Schedule::Interval { minutes },
            domain::Schedule::Cron { expression, zone } => Schedule::Cron { expression, zone },
        },
        enabled: task.enabled,
        running: task.running,
        next: task.next,
        last: task.last.map(|run| TaskRun {
            at: run.at,
            error: run.error,
        }),
    }
}

fn domain_action(action: Action) -> domain::Action {
    match action {
        Action::Backup { keep } => domain::Action::Backup { keep },
        Action::Restart { warn_minutes } => domain::Action::Restart { warn_minutes },
        Action::Stop { warn_minutes } => domain::Action::Stop { warn_minutes },
        Action::Start => domain::Action::Start,
        Action::Command { command } => domain::Action::Command { command },
    }
}

fn domain_schedule(schedule: Schedule) -> domain::Schedule {
    match schedule {
        Schedule::Weekly { days, time, zone } => domain::Schedule::Weekly { days, time, zone },
        Schedule::Interval { minutes } => domain::Schedule::Interval { minutes },
        Schedule::Cron { expression, zone } => domain::Schedule::Cron { expression, zone },
    }
}
