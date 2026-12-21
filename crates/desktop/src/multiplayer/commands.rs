use minecraft::instance::{InstanceError, Instances};
use minecraft::multiplayer::{NewServer, SavedServer};
use tauri::State;
use uuid::Uuid;

use crate::command::CommandResult;
use crate::instance::Processes;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn saved_servers(
    instances: State<'_, Instances>,
    instance_id: Uuid,
) -> CommandResult<Vec<SavedServer>> {
    instances.get(instance_id).await?;
    Ok(instances.servers(instance_id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, processes, server), fields(%instance_id), err(level = "warn", Debug))]
pub async fn add_server(
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    instance_id: Uuid,
    server: NewServer,
) -> CommandResult<()> {
    ensure_idle(&processes, instance_id)?;
    Ok(instances.add_server(instance_id, &server).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, processes, address, server), fields(%instance_id), err(level = "warn", Debug))]
pub async fn update_server(
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    instance_id: Uuid,
    address: String,
    server: NewServer,
) -> CommandResult<()> {
    ensure_idle(&processes, instance_id)?;
    Ok(instances
        .update_server(instance_id, &address, &server)
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, processes, address), fields(%instance_id), err(level = "warn", Debug))]
pub async fn remove_server(
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    instance_id: Uuid,
    address: String,
) -> CommandResult<()> {
    ensure_idle(&processes, instance_id)?;
    Ok(instances.remove_server(instance_id, &address).await?)
}

fn ensure_idle(processes: &Processes, id: Uuid) -> Result<(), InstanceError> {
    if processes.is_active(id) {
        Err(InstanceError::Running(id))
    } else {
        Ok(())
    }
}
