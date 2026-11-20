use crate::access::{EntryAccess, JobAccess};
use crate::backup::{
    ServerBackupCreate, ServerBackupList, ServerBackupRemove, ServerBackupRestore,
};
use crate::entry::{ServerConfigSet, ServerRemove, ServerRename, ServerStop};
use crate::error::{EntryKind, EntryTarget};
use crate::files::{
    ServerFilesCopy, ServerFilesExtract, ServerFilesList, ServerFilesMkdir, ServerFilesMove,
    ServerFilesRead, ServerFilesRemove, ServerFilesWrite,
};
use crate::job::Job;
use crate::server::{
    ServerCommand, ServerCreate, ServerDetail, ServerList, ServerPing, ServerRestart, ServerStart,
    ServerStatus, ServerUpdate, ServerWorlds,
};
use crate::tasks::{ServerTaskList, ServerTaskRemove, ServerTaskSave};
use crate::Contract;

fn server(reference: &str) -> Vec<EntryTarget> {
    vec![EntryTarget::new(EntryKind::Server, reference)]
}

macro_rules! acts_on {
    ($($contract:ty => |$params:ident| $touched:expr),+ $(,)?) => {$(
        impl EntryAccess for $contract {
            fn touches($params: &<$contract as Contract>::Params) -> Vec<EntryTarget> {
                $touched
            }

            fn creates(_: &<$contract as Contract>::Result) -> Vec<EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

acts_on!(
    ServerList => |_p| Vec::new(),
    ServerCreate => |_p| Vec::new(),
    ServerDetail => |p| server(&p.server),
    ServerStatus => |p| server(&p.server),
    ServerPing => |p| server(&p.server),
    ServerWorlds => |p| server(&p.server),
    ServerBackupList => |p| server(&p.server),
    ServerTaskList => |p| server(&p.server),
    ServerUpdate => |p| server(&p.server),
    ServerRename => |p| vec![p.target.clone()],
    ServerRemove => |p| vec![p.clone()],
    ServerConfigSet => |p| vec![p.target.clone()],
    ServerStart => |p| server(&p.server),
    ServerStop => |p| vec![p.target.clone()],
    ServerRestart => |p| server(&p.server),
    ServerCommand => |p| server(&p.server),
    ServerFilesList => |p| server(&p.server),
    ServerFilesRead => |p| server(&p.server),
    ServerFilesWrite => |p| server(&p.server),
    ServerFilesMkdir => |p| server(&p.server),
    ServerFilesMove => |p| server(&p.server),
    ServerFilesCopy => |p| server(&p.server),
    ServerFilesRemove => |p| server(&p.server),
    ServerFilesExtract => |p| server(&p.server),
    ServerBackupCreate => |p| server(&p.server),
    ServerBackupRestore => |p| server(&p.server),
    ServerBackupRemove => |p| server(&p.server),
    ServerTaskSave => |p| server(&p.server),
    ServerTaskRemove => |p| server(&p.server),
);

impl JobAccess for ServerCreate {
    fn creates_done(done: &<ServerCreate as Job>::Done) -> Vec<EntryTarget> {
        server(&done.server.id)
    }
}

macro_rules! makes_nothing {
    ($($contract:ty),+) => {$(
        impl JobAccess for $contract {
            fn creates_done(_: &<$contract as Job>::Done) -> Vec<EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

makes_nothing!(ServerUpdate, ServerBackupCreate, ServerBackupRestore);
