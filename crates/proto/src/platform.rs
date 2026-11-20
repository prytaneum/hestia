use crate::access::{EntryAccess, JobAccess};
use crate::accounts::AccountList;
use crate::entry::{EntryFlavors, EntryLoaders, EntryVersions};
use crate::error::EntryTarget;
use crate::java::{JavaInstall, JavaList, JavaReleases, JavaUninstall};
use crate::job::Job;
use crate::process::ProcessList;
use crate::Contract;

macro_rules! touches_nothing {
    ($($contract:ty),+) => {$(
        impl EntryAccess for $contract {
            fn touches(_: &<$contract as Contract>::Params) -> Vec<EntryTarget> {
                Vec::new()
            }

            fn creates(_: &<$contract as Contract>::Result) -> Vec<EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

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
