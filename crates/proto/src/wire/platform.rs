use crate::accounts::AccountList;
use crate::entry::{EntryFlavors, EntryLoaders, EntryVersions, ProcessList};
use crate::error::EntryTarget;
use crate::game::{JavaInstall, JavaList, JavaReleases, JavaUninstall};
use crate::wire::{touches_nothing, Job, JobAccess};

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
