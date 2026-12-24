use serde::Serialize;
use ts_rs::TS;

use crate::backups::{
    CreateBackup, CreateFromBackup, ListBackups, ListOrphanedBackups, RemoveBackup, RestoreBackup,
};
use crate::catalog::{
    GetProject, ListCategories, ListProjectVersions, ListProviders, RemoveProviderKey,
    SearchCatalog, SetProviderKey,
};
use crate::content::{
    CheckContent, InstallContent, ListContent, ListContentUpdates, RemoveContent, ToggleContent,
    TrackContent,
};
use crate::files::{CreateFolder, ListFiles, MoveFile, RemoveFile};
use crate::packs::{CreateFromPack, GetPack, GetPackUpdate, InstallPack, UnlinkPack};
use crate::players::{ChangePlayer, GetPlayer, ListPlayers, UpdateWhitelist};
use crate::protocol::{Envelope, Route};
use crate::servers::{
    CreateServer, DuplicateServer, GetProperties, GetServerIcon, GetSoftwareUpdate, InstallServer,
    KillServer, ListJavaVersions, ListLogFiles, ListServers, ListSoftware,
    ListSoftwareGameVersions, ListSoftwareVersions, ReadLogFile, RemoveServer, RemoveServerIcon,
    RestartServer, StartServer, StopServer, UpdateProperties, UpdateServer,
};
use crate::system::GetDiskUsage;
use crate::tasks::{CreateTask, ListTasks, PreviewSchedule, RemoveTask, RunTask, UpdateTask};
use crate::worlds::{ListWorlds, RemoveWorld, UseWorld};

pub trait RouteVisitor {
    fn visit<R>(&mut self)
    where
        R: Route + TS + Send + Sync + 'static,
        R::Body: TS + Send + Sync + 'static,
        <R::Response as Envelope>::Payload: Serialize + TS + 'static;
}

pub fn routes(visitor: &mut impl RouteVisitor) {
    visitor.visit::<ListServers>();
    visitor.visit::<CreateServer>();
    visitor.visit::<DuplicateServer>();
    visitor.visit::<UpdateServer>();
    visitor.visit::<RemoveServer>();
    visitor.visit::<InstallServer>();
    visitor.visit::<GetServerIcon>();
    visitor.visit::<RemoveServerIcon>();
    visitor.visit::<ListJavaVersions>();
    visitor.visit::<ListLogFiles>();
    visitor.visit::<ReadLogFile>();
    visitor.visit::<StartServer>();
    visitor.visit::<StopServer>();
    visitor.visit::<RestartServer>();
    visitor.visit::<KillServer>();
    visitor.visit::<GetProperties>();
    visitor.visit::<UpdateProperties>();
    visitor.visit::<ListSoftware>();
    visitor.visit::<ListSoftwareGameVersions>();
    visitor.visit::<ListSoftwareVersions>();
    visitor.visit::<GetSoftwareUpdate>();
    visitor.visit::<ListContent>();
    visitor.visit::<ListContentUpdates>();
    visitor.visit::<CheckContent>();
    visitor.visit::<InstallContent>();
    visitor.visit::<ToggleContent>();
    visitor.visit::<TrackContent>();
    visitor.visit::<RemoveContent>();
    visitor.visit::<ListProviders>();
    visitor.visit::<SearchCatalog>();
    visitor.visit::<ListCategories>();
    visitor.visit::<GetProject>();
    visitor.visit::<ListProjectVersions>();
    visitor.visit::<SetProviderKey>();
    visitor.visit::<RemoveProviderKey>();
    visitor.visit::<GetPack>();
    visitor.visit::<GetPackUpdate>();
    visitor.visit::<InstallPack>();
    visitor.visit::<CreateFromPack>();
    visitor.visit::<UnlinkPack>();
    visitor.visit::<ListWorlds>();
    visitor.visit::<UseWorld>();
    visitor.visit::<RemoveWorld>();
    visitor.visit::<ListPlayers>();
    visitor.visit::<GetPlayer>();
    visitor.visit::<ChangePlayer>();
    visitor.visit::<UpdateWhitelist>();
    visitor.visit::<ListFiles>();
    visitor.visit::<CreateFolder>();
    visitor.visit::<MoveFile>();
    visitor.visit::<RemoveFile>();
    visitor.visit::<ListBackups>();
    visitor.visit::<CreateBackup>();
    visitor.visit::<ListOrphanedBackups>();
    visitor.visit::<RemoveBackup>();
    visitor.visit::<RestoreBackup>();
    visitor.visit::<CreateFromBackup>();
    visitor.visit::<ListTasks>();
    visitor.visit::<CreateTask>();
    visitor.visit::<UpdateTask>();
    visitor.visit::<RemoveTask>();
    visitor.visit::<RunTask>();
    visitor.visit::<PreviewSchedule>();
    visitor.visit::<GetDiskUsage>();
}
