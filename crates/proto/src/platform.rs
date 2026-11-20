//! The platform channels a plugin reaches through `hestia:game`: the catalogue,
//! Java, accounts and processes. None acts on an entry, so each states that on
//! purpose; `process.list` is narrowed to the plugin's scope by its adapter.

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
