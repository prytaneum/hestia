use crate::accounts::AccountList;
use crate::entry::{EntryFlavors, EntryLoaders, EntryVersions, ProcessList};
use crate::game::{JavaInstall, JavaList, JavaReleases, JavaUninstall};
use crate::wire::{makes_nothing, touches_nothing};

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

makes_nothing!(JavaInstall);
