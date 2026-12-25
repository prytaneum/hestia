use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use minecraft::auth::Auth;
use minecraft::content::Content;
use minecraft::install::Installer;
use minecraft::instance::{
    Candidate, ExportRequest, InstanceError, Instances, LaunchOptions, Launched, Launcher,
    PackOrigin, Place, Stage, Toolkit,
};
use minecraft::java::Java;
use minecraft::loader::Loaders;
use minecraft::multiplayer::ServerJoin;
use minecraft::process::{Direct, LogLine};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::oneshot;
use uuid::Uuid;

use super::Processes;
use super::events::{
    EXPORTED_EVENT, ExportedEvent, LOG_EVENT, LogEvent, PACK_LINK_FAILED_EVENT, PackLinkFailedEvent,
};
use super::status::InstanceStatus;
use super::usage;
use crate::multiplayer::{JOINED_EVENT, JoinedEvent};
use crate::presence::Presence;

const EMIT_INTERVAL: Duration = Duration::from_millis(100);
const FLUSH_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone)]
pub enum Operation {
    Install,
    Repair,
    Launch(LaunchOptions),
    Pack(PackOrigin),
    Import(Box<Candidate>),
    Export(Box<ExportRequest>),
    Duplicate(Uuid),
}

pub async fn start(app: &AppHandle, id: Uuid, operation: Operation) -> Result<(), InstanceError> {
    let instances = app.state::<Instances>();
    let processes = app.state::<Processes>();
    instances.get(id).await?;
    if processes.is_active(id) || instances.running(id).await.is_some() {
        return Err(InstanceError::Running(id));
    }
    processes.begin(app, id, matches!(operation, Operation::Launch(_)))?;
    let app = app.clone();
    tauri::async_runtime::spawn(async move { run(&app, id, operation).await });
    Ok(())
}

#[tracing::instrument(skip(app, operation), fields(%id))]
async fn run(app: &AppHandle, id: Uuid, operation: Operation) {
    let processes = app.state::<Processes>();
    let mut last_emit: Option<Instant> = None;
    let on_stage = |stage: Stage| {
        let progress = matches!(
            stage,
            Stage::Java { .. }
                | Stage::Downloading { .. }
                | Stage::Copying { .. }
                | Stage::Exporting { .. }
        );
        if !progress || last_emit.is_none_or(|at| at.elapsed() >= EMIT_INTERVAL) {
            last_emit = Some(Instant::now());
            processes.set(app, id, stage.into());
        }
    };

    let duplicating = matches!(operation, Operation::Duplicate(_));
    let result = match operation {
        Operation::Install | Operation::Repair => {
            let instances = app.state::<Instances>();
            let loaders = app.state::<Loaders>();
            let installer = app.state::<Installer>();
            let java = app.state::<Java>();
            let force = matches!(operation, Operation::Repair);
            instances
                .install(id, toolkit(&loaders, &installer, &java), force, on_stage)
                .await
                .map(|()| InstanceStatus::Idle)
        }
        Operation::Launch(options) => launch(app, id, options, on_stage).await,
        Operation::Pack(origin) => {
            let instances = app.state::<Instances>();
            let loaders = app.state::<Loaders>();
            let content = app.state::<Content>();
            instances
                .apply_pack(id, &loaders, &content, &origin, on_stage)
                .await
                .map(|()| InstanceStatus::Idle)
        }
        Operation::Import(candidate) => import(app, id, &candidate, on_stage)
            .await
            .map(|()| InstanceStatus::Idle),
        Operation::Export(request) => {
            let instances = app.state::<Instances>();
            let content = app.state::<Content>();
            instances
                .export(id, &content, &request, on_stage)
                .await
                .map(|exported| {
                    let _ = app.emit(EXPORTED_EVENT, ExportedEvent { id, exported });
                    InstanceStatus::Idle
                })
        }
        Operation::Duplicate(source) => {
            let instances = app.state::<Instances>();
            let copied = instances.copy_files(source, id, on_stage).await;
            processes.release(source);
            copied.map(|()| InstanceStatus::Idle)
        }
    };
    match result {
        Ok(status) => processes.set(app, id, status),
        Err(error) => {
            tracing::warn!(%error, "instance operation failed");
            processes.set(
                app,
                id,
                InstanceStatus::Failed {
                    error: error.into(),
                },
            );
            if duplicating {
                discard(app, id).await;
            }
        }
    }
}

async fn discard(app: &AppHandle, id: Uuid) {
    match app.state::<Instances>().remove(id).await {
        Ok(()) => app.state::<Processes>().set(app, id, InstanceStatus::Idle),
        Err(error) => tracing::warn!(%id, %error, "unfinished copy left in the list"),
    }
}

async fn import(
    app: &AppHandle,
    id: Uuid,
    candidate: &Candidate,
    mut on_stage: impl FnMut(Stage),
) -> Result<(), InstanceError> {
    let instances = app.state::<Instances>();
    instances.apply_import(id, candidate, &mut on_stage).await?;
    let Some(request) = &candidate.pack else {
        return Ok(());
    };
    let content = app.state::<Content>();
    if let Err(error) = instances
        .link_pack(id, &content, request, &mut on_stage)
        .await
    {
        tracing::warn!(%error, "modpack link failed, instance left unlinked");
        let _ = app.emit(
            PACK_LINK_FAILED_EVENT,
            PackLinkFailedEvent {
                id,
                error: error.into(),
            },
        );
    }
    Ok(())
}

async fn launch(
    app: &AppHandle,
    id: Uuid,
    options: LaunchOptions,
    on_stage: impl FnMut(Stage),
) -> Result<InstanceStatus, InstanceError> {
    let instances = app.state::<Instances>();
    let processes = app.state::<Processes>();
    let loaders = app.state::<Loaders>();
    let installer = app.state::<Installer>();
    let java = app.state::<Java>();
    let auth = app.state::<Auth>();
    let content = app.state::<Content>();

    let Launched {
        process,
        offline,
        detectable,
        warnings,
    } = instances
        .launch(
            id,
            &Launcher {
                toolkit: toolkit(&loaders, &installer, &java),
                auth: &auth,
                content: &content,
                detectable: app.state::<Presence>().wants_detection(),
            },
            options,
            on_stage,
        )
        .await?;
    let (stop, stopped) = oneshot::channel();
    processes.started(
        app,
        id,
        InstanceStatus::Running {
            pid: process.pid(),
            offline,
            memory_max: Some(process.memory_max()),
            warnings,
        },
        detectable,
        stop,
    );
    if let Some(pid) = process.pid() {
        usage::track(app, id, pid);
    }

    let pending = Arc::new(Mutex::new(Vec::new()));
    let done = Arc::new(AtomicBool::new(false));
    tauri::async_runtime::spawn(flush(app.clone(), id, pending.clone(), done.clone()));

    let result = process
        .wait(
            async {
                let _ = stopped.await;
            },
            |line: LogLine| {
                if let Some(join) = ServerJoin::detect(&line.message) {
                    tauri::async_runtime::spawn(joined(app.clone(), id, join));
                }
                if let Some(place) = Place::detect(&line.message) {
                    processes.moved(id, place);
                }
                processes.push_log(id, line.clone());
                pending
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(line);
            },
        )
        .await;
    done.store(true, Ordering::Release);
    instances.sync(id, None).await;
    instances.sync_packs(id, &content, None).await;
    result
        .map(|code| InstanceStatus::Exited { code })
        .map_err(|error| InstanceError::Internal(error.to_string()))
}

async fn joined(app: AppHandle, id: Uuid, join: ServerJoin) {
    match app
        .state::<Instances>()
        .record_join(id, &join.address)
        .await
    {
        Ok(()) => {
            let _ = app.emit(JOINED_EVENT, JoinedEvent { instance_id: id });
        }
        Err(error) => tracing::warn!(%id, %error, "failed to record server join"),
    }
}

async fn flush(app: AppHandle, id: Uuid, pending: Arc<Mutex<Vec<LogLine>>>, done: Arc<AtomicBool>) {
    let mut interval = tokio::time::interval(FLUSH_INTERVAL);
    loop {
        interval.tick().await;
        let finished = done.load(Ordering::Acquire);
        let lines = std::mem::take(&mut *pending.lock().unwrap_or_else(PoisonError::into_inner));
        if !lines.is_empty() {
            let _ = app.emit(LOG_EVENT, LogEvent { id, lines });
        }
        if finished {
            break;
        }
    }
}

fn toolkit<'a>(loaders: &'a Loaders, installer: &'a Installer, java: &'a Java) -> Toolkit<'a> {
    Toolkit {
        loaders,
        installer,
        java,
        runner: &Direct,
    }
}
