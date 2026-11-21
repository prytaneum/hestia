use crate::access::{touches_nothing, JobAccess};
use crate::accounts::AccountList;
use crate::entry::{EntryFlavors, EntryLoaders, EntryVersions};
use crate::error::EntryTarget;
use crate::java::{JavaInstall, JavaList, JavaReleases, JavaUninstall};
use crate::job::Job;
use crate::process::ProcessList;

// `process.list` is narrowed to the plugin's scope by its adapter.
touches_nothing!(
    EntryFlavors,
    EntryVersions,
    EntryLoaders,
    JavaList,
    JavaReleases,
    JavaInstall,
    JavaUninstall,
    AccountList,
    ProcessList
);

impl JobAccess for JavaInstall {
    fn creates_done(_: &<JavaInstall as Job>::Done) -> Vec<EntryTarget> {
        Vec::new()
    }
}
