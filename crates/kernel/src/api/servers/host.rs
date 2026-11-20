use proto::backup::{
    ServerBackupCreate, ServerBackupCreateParams, ServerBackupList, ServerBackupRef,
    ServerBackupRemove, ServerBackupRestore, ServerBackupRestoreParams,
};
use proto::entry::{
    EntryConfigSetParams, EntryRenameParams, EntryStopParams, ServerConfigSet, ServerRemove,
    ServerRename, ServerStop,
};
use proto::error::{EntryKind, EntryTarget};
use proto::files::{
    ServerFileParams, ServerFileTransferParams, ServerFileWriteParams, ServerFilesCopy,
    ServerFilesExtract, ServerFilesList, ServerFilesMkdir, ServerFilesMove, ServerFilesRead,
    ServerFilesRemove, ServerFilesRemoveParams, ServerFilesWrite,
};
use proto::server::{
    ServerCommand, ServerCommandParams, ServerCreate, ServerDetail, ServerList, ServerPing,
    ServerRef, ServerRestart, ServerStart, ServerStatus, ServerUpdate, ServerUpdateParams,
    ServerWorlds,
};
use proto::tasks::{
    ServerTask, ServerTaskList, ServerTaskRemove, ServerTaskRemoveParams, ServerTaskSave,
    ServerTaskSaveParams, TaskAction,
};
use proto::Empty;
use wasmtime::component::{HasSelf, Linker};

use super::bindings::hestia::servers::{
    server_backup, server_console, server_control, server_files, server_files_read, server_manage,
    server_read, server_restore, server_tasks, types,
};
use super::paths::confine;
use super::table::{BACKUP, CONSOLE, CONTROL, FILES, FILES_READ, MANAGE, READ, RESTORE, TASKS};
use crate::api::Link;
use crate::runtime::{GuestError, SandboxError, State};

fn named(server: String) -> ServerRef {
    ServerRef { server }
}

fn target(server: String) -> EntryTarget {
    EntryTarget::new(EntryKind::Server, server)
}

impl State {
    fn confined(
        &self,
        link: &Link,
        permission: &'static str,
        path: &str,
    ) -> Result<String, GuestError> {
        confine(&self.paths_granted(permission), path).map_err(|refused| {
            tracing::warn!(
                permission,
                ?refused,
                "a file path outside the plugin's scope"
            );
            link.log.denied(link.site.0, link.site.1, permission);
            GuestError::Denied(permission.to_owned())
        })
    }

    // A saved task later runs its action, so saving it needs the permission that action uses.
    fn holds_for_task(&self, link: &Link, action: TaskAction) -> Result<(), GuestError> {
        let needed: &[&'static str] = match action {
            TaskAction::Restart => &[CONTROL],
            TaskAction::Command => &[CONSOLE],
            TaskAction::Backup => &[BACKUP, RESTORE],
        };
        match needed.iter().find(|permission| !self.holds(permission)) {
            Some(missing) => {
                link.log.denied(link.site.0, link.site.1, missing);
                Err(GuestError::Denied((*missing).to_owned()))
            }
            None => Ok(()),
        }
    }
}

impl types::Host for State {}

impl server_read::Host for State {
    async fn list(&mut self) -> Result<Vec<types::Server>, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "list"))?;
        let servers = link.call::<ServerList>(&Empty {}).await?;
        Ok(servers
            .into_iter()
            .filter(|server| link.in_scope(&server.id))
            .map(Into::into)
            .collect())
    }

    async fn details(&mut self, server: String) -> Result<types::ServerDetails, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "details"))?;
        Ok(link.call::<ServerDetail>(&named(server)).await?.into())
    }

    async fn status(&mut self, server: String) -> Result<types::Server, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "status"))?;
        Ok(link.call::<ServerStatus>(&named(server)).await?.into())
    }

    async fn ping(&mut self, server: String) -> Result<types::PingReply, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "ping"))?;
        Ok(link.call::<ServerPing>(&named(server)).await?.into())
    }

    async fn worlds(&mut self, server: String) -> Result<Vec<types::WorldInfo>, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "worlds"))?;
        let worlds = link.call::<ServerWorlds>(&named(server)).await?;
        Ok(worlds.into_iter().map(Into::into).collect())
    }

    async fn backups(&mut self, server: String) -> Result<Vec<types::Backup>, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "backups"))?;
        let backups = link.call::<ServerBackupList>(&named(server)).await?;
        Ok(backups.into_iter().map(Into::into).collect())
    }

    async fn tasks(&mut self, server: String) -> Result<Vec<types::Task>, GuestError> {
        let link = self.link(Some(READ), ("hestia:servers/server-read", "tasks"))?;
        let tasks = link.call::<ServerTaskList>(&named(server)).await?;
        Ok(tasks.into_iter().map(Into::into).collect())
    }
}

impl server_manage::Host for State {
    async fn create(&mut self, spec: types::NewServer) -> Result<types::Server, GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:servers/server-manage", "create"))?;
        let done = link.run_job::<ServerCreate>(&spec.into()).await?;
        Ok(done.server.into())
    }

    async fn change_version(
        &mut self,
        server: String,
        version: String,
        loader_version: Option<String>,
        allow_downgrade: bool,
        restart: bool,
    ) -> Result<types::Server, GuestError> {
        let link = self.link(
            Some(MANAGE),
            ("hestia:servers/server-manage", "change-version"),
        )?;
        let done = link
            .run_job::<ServerUpdate>(&ServerUpdateParams {
                server,
                version,
                loader_version,
                allow_downgrade,
                restart,
                ..ServerUpdateParams::default()
            })
            .await?;
        Ok(done.server.into())
    }

    async fn rename(&mut self, server: String, name: String) -> Result<(), GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:servers/server-manage", "rename"))?;
        link.call::<ServerRename>(&EntryRenameParams {
            target: target(server),
            name,
        })
        .await?;
        Ok(())
    }

    async fn remove(&mut self, server: String) -> Result<(), GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:servers/server-manage", "remove"))?;
        link.call::<ServerRemove>(&target(server)).await?;
        Ok(())
    }

    async fn set_config(
        &mut self,
        server: String,
        key: String,
        value: String,
    ) -> Result<(), GuestError> {
        let link = self.link(Some(MANAGE), ("hestia:servers/server-manage", "set-config"))?;
        link.call::<ServerConfigSet>(&EntryConfigSetParams {
            target: target(server),
            key,
            value,
        })
        .await?;
        Ok(())
    }
}

impl server_control::Host for State {
    async fn start(&mut self, server: String) -> Result<(), GuestError> {
        let link = self.link(Some(CONTROL), ("hestia:servers/server-control", "start"))?;
        link.call::<ServerStart>(&named(server)).await?;
        Ok(())
    }

    async fn stop(&mut self, server: String) -> Result<(), GuestError> {
        let link = self.link(Some(CONTROL), ("hestia:servers/server-control", "stop"))?;
        link.call::<ServerStop>(&EntryStopParams {
            target: target(server),
            session: None,
        })
        .await?;
        Ok(())
    }

    async fn restart(&mut self, server: String) -> Result<(), GuestError> {
        let link = self.link(Some(CONTROL), ("hestia:servers/server-control", "restart"))?;
        link.call::<ServerRestart>(&named(server)).await?;
        Ok(())
    }
}

impl server_console::Host for State {
    async fn command(&mut self, server: String, command: String) -> Result<String, GuestError> {
        let link = self.link(Some(CONSOLE), ("hestia:servers/server-console", "command"))?;
        let answered = link
            .call::<ServerCommand>(&ServerCommandParams { server, command })
            .await?;
        Ok(answered.response)
    }
}

impl server_files_read::Host for State {
    async fn list(
        &mut self,
        server: String,
        path: String,
    ) -> Result<Vec<types::FileEntry>, GuestError> {
        let link = self.link(
            Some(FILES_READ),
            ("hestia:servers/server-files-read", "list"),
        )?;
        let path = self.confined(&link, FILES_READ, &path)?;
        let entries = link
            .call::<ServerFilesList>(&ServerFileParams { server, path })
            .await?;
        Ok(entries.into_iter().map(Into::into).collect())
    }

    async fn read(&mut self, server: String, path: String) -> Result<String, GuestError> {
        let link = self.link(
            Some(FILES_READ),
            ("hestia:servers/server-files-read", "read"),
        )?;
        let path = self.confined(&link, FILES_READ, &path)?;
        let file = link
            .call::<ServerFilesRead>(&ServerFileParams { server, path })
            .await?;
        Ok(file.content)
    }
}

impl server_files::Host for State {
    async fn write(
        &mut self,
        server: String,
        path: String,
        content: String,
    ) -> Result<(), GuestError> {
        let link = self.link(Some(FILES), ("hestia:servers/server-files", "write"))?;
        let path = self.confined(&link, FILES, &path)?;
        link.call::<ServerFilesWrite>(&ServerFileWriteParams {
            server,
            path,
            content,
        })
        .await?;
        Ok(())
    }

    async fn make_directory(&mut self, server: String, path: String) -> Result<(), GuestError> {
        let link = self.link(
            Some(FILES),
            ("hestia:servers/server-files", "make-directory"),
        )?;
        let path = self.confined(&link, FILES, &path)?;
        link.call::<ServerFilesMkdir>(&ServerFileParams { server, path })
            .await?;
        Ok(())
    }

    async fn move_(&mut self, server: String, from: String, to: String) -> Result<(), GuestError> {
        let link = self.link(Some(FILES), ("hestia:servers/server-files", "move"))?;
        let (from, to) = (
            self.confined(&link, FILES, &from)?,
            self.confined(&link, FILES, &to)?,
        );
        link.call::<ServerFilesMove>(&ServerFileTransferParams { server, from, to })
            .await?;
        Ok(())
    }

    async fn copy(&mut self, server: String, from: String, to: String) -> Result<(), GuestError> {
        let link = self.link(Some(FILES), ("hestia:servers/server-files", "copy"))?;
        let (from, to) = (
            self.confined(&link, FILES, &from)?,
            self.confined(&link, FILES, &to)?,
        );
        link.call::<ServerFilesCopy>(&ServerFileTransferParams { server, from, to })
            .await?;
        Ok(())
    }

    async fn remove(&mut self, server: String, paths: Vec<String>) -> Result<(), GuestError> {
        let link = self.link(Some(FILES), ("hestia:servers/server-files", "remove"))?;
        let paths = paths
            .iter()
            .map(|path| self.confined(&link, FILES, path))
            .collect::<Result<Vec<_>, _>>()?;
        link.call::<ServerFilesRemove>(&ServerFilesRemoveParams { server, paths })
            .await?;
        Ok(())
    }

    async fn extract(
        &mut self,
        server: String,
        from: String,
        to: String,
    ) -> Result<(), GuestError> {
        let link = self.link(Some(FILES), ("hestia:servers/server-files", "extract"))?;
        let (from, to) = (
            self.confined(&link, FILES, &from)?,
            self.confined(&link, FILES, &to)?,
        );
        link.call::<ServerFilesExtract>(&ServerFileTransferParams { server, from, to })
            .await?;
        Ok(())
    }
}

impl server_backup::Host for State {
    async fn create(&mut self, server: String) -> Result<types::Backup, GuestError> {
        let link = self.link(Some(BACKUP), ("hestia:servers/server-backup", "create"))?;
        let done = link
            .run_job::<ServerBackupCreate>(&ServerBackupCreateParams {
                server,
                id: String::new(),
            })
            .await?;
        Ok(done.backup.into())
    }
}

impl server_restore::Host for State {
    async fn restore(
        &mut self,
        server: String,
        backup: String,
    ) -> Result<types::Backup, GuestError> {
        let link = self.link(Some(RESTORE), ("hestia:servers/server-restore", "restore"))?;
        let done = link
            .run_job::<ServerBackupRestore>(&ServerBackupRestoreParams {
                server,
                backup,
                id: String::new(),
            })
            .await?;
        Ok(done.backup.into())
    }

    async fn remove(&mut self, server: String, backup: String) -> Result<(), GuestError> {
        let link = self.link(Some(RESTORE), ("hestia:servers/server-restore", "remove"))?;
        link.call::<ServerBackupRemove>(&ServerBackupRef { server, backup })
            .await?;
        Ok(())
    }
}

impl server_tasks::Host for State {
    async fn save(&mut self, server: String, task: types::Task) -> Result<types::Task, GuestError> {
        let link = self.link(Some(TASKS), ("hestia:servers/server-tasks", "save"))?;
        let task = ServerTask::from(task);
        self.holds_for_task(&link, task.action)?;
        let saved = link
            .call::<ServerTaskSave>(&ServerTaskSaveParams { server, task })
            .await?;
        Ok(saved.into())
    }

    async fn remove(&mut self, server: String, id: String) -> Result<(), GuestError> {
        let link = self.link(Some(TASKS), ("hestia:servers/server-tasks", "remove"))?;
        link.call::<ServerTaskRemove>(&ServerTaskRemoveParams { server, id })
            .await?;
        Ok(())
    }
}

pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    types::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        .and_then(|()| server_read::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| server_manage::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| {
            server_control::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .and_then(|()| {
            server_console::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .and_then(|()| {
            server_files_read::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .and_then(|()| server_files::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| server_backup::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .and_then(|()| {
            server_restore::add_to_linker::<State, HasSelf<State>>(linker, |state| state)
        })
        .and_then(|()| server_tasks::add_to_linker::<State, HasSelf<State>>(linker, |state| state))
        .map_err(SandboxError::Engine)
}
