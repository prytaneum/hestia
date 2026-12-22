use serde::Serialize;
use ts_rs::TS;

use crate::content::{
    GetCurseForgeKey, InstallContent, ListContent, ListContentUpdates, RemoveContent, ToggleContent,
};
use crate::protocol::{Envelope, Route};
use crate::servers::{
    CreateServer, GetProperties, InstallServer, KillServer, ListServers, ListSoftware,
    ListSoftwareGameVersions, ListSoftwareVersions, RemoveServer, RestartServer, StartServer,
    StopServer, UpdateProperties, UpdateServer,
};
use crate::system::GetDiskUsage;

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
    visitor.visit::<UpdateServer>();
    visitor.visit::<RemoveServer>();
    visitor.visit::<InstallServer>();
    visitor.visit::<StartServer>();
    visitor.visit::<StopServer>();
    visitor.visit::<RestartServer>();
    visitor.visit::<KillServer>();
    visitor.visit::<GetProperties>();
    visitor.visit::<UpdateProperties>();
    visitor.visit::<ListSoftware>();
    visitor.visit::<ListSoftwareGameVersions>();
    visitor.visit::<ListSoftwareVersions>();
    visitor.visit::<ListContent>();
    visitor.visit::<ListContentUpdates>();
    visitor.visit::<InstallContent>();
    visitor.visit::<ToggleContent>();
    visitor.visit::<RemoveContent>();
    visitor.visit::<GetCurseForgeKey>();
    visitor.visit::<GetDiskUsage>();
}
