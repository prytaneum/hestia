use crate::access::{EntryAccess, JobAccess};
use crate::content::*;
use crate::error::EntryTarget;
use crate::job::Job;
use crate::modpack::*;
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

macro_rules! touches_target {
    ($($contract:ty),+) => {$(
        impl EntryAccess for $contract {
            fn touches(params: &<$contract as Contract>::Params) -> Vec<EntryTarget> {
                vec![params.target.clone()]
            }

            fn creates(_: &<$contract as Contract>::Result) -> Vec<EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

macro_rules! entry_job {
    ($($contract:ty),+) => {$(
        impl JobAccess for $contract {
            fn creates_done(_: &<$contract as Job>::Done) -> Vec<EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

touches_nothing!(
    ContentSources,
    ContentSearch,
    ContentProjectGet,
    ContentVersions
);

touches_target!(
    ServerContentAdd,
    InstanceContentAdd,
    ServerContentList,
    InstanceContentList,
    ServerContentRemove,
    InstanceContentRemove,
    ServerContentUpdate,
    InstanceContentUpdate,
    ServerContentEnable,
    InstanceContentEnable,
    ServerContentHold,
    InstanceContentHold,
    ServerContentCheckUpdates,
    InstanceContentCheckUpdates,
    ServerContentSetVersion,
    InstanceContentSetVersion,
    ServerModpackUpdate,
    InstanceModpackUpdate
);

entry_job!(
    ServerContentAdd,
    InstanceContentAdd,
    ServerContentUpdate,
    InstanceContentUpdate,
    ServerContentSetVersion,
    InstanceContentSetVersion,
    ServerModpackUpdate,
    InstanceModpackUpdate
);

macro_rules! modpack_install {
    ($contract:ty, $kind:expr) => {
        impl EntryAccess for $contract {
            fn touches(params: &<$contract as Contract>::Params) -> Vec<EntryTarget> {
                match &params.target {
                    ModpackTarget::Existing { entry } => {
                        vec![EntryTarget::new($kind, entry.clone())]
                    }
                    ModpackTarget::Create { .. } => Vec::new(),
                }
            }

            fn creates(_: &<$contract as Contract>::Result) -> Vec<EntryTarget> {
                Vec::new()
            }
        }

        impl JobAccess for $contract {
            fn creates_done(done: &<$contract as Job>::Done) -> Vec<EntryTarget> {
                vec![EntryTarget::new($kind, done.entry.clone())]
            }
        }
    };
}

modpack_install!(ServerModpackInstall, crate::error::EntryKind::Server);
modpack_install!(InstanceModpackInstall, crate::error::EntryKind::Instance);
