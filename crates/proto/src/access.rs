use crate::contract::Contract;
use crate::error::EntryTarget;
use crate::job::Job;

pub trait EntryAccess: Contract {
    /// The router refuses the call unless every target is in the scope of every plugin in the call chain.
    fn touches(params: &Self::Params) -> Vec<EntryTarget>;

    /// Joins the calling plugin's scope.
    fn creates(result: &Self::Result) -> Vec<EntryTarget>;
}

/// [`EntryAccess::creates`] of a job answers only the start, which makes none.
pub trait JobAccess: Job + EntryAccess {
    fn creates_done(done: &Self::Done) -> Vec<EntryTarget>;
}

macro_rules! touches_nothing {
    ($($contract:ty),+ $(,)?) => {$(
        impl $crate::access::EntryAccess for $contract {
            fn touches(
                _: &<$contract as $crate::contract::Contract>::Params,
            ) -> Vec<$crate::error::EntryTarget> {
                Vec::new()
            }

            fn creates(
                _: &<$contract as $crate::contract::Contract>::Result,
            ) -> Vec<$crate::error::EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

macro_rules! touches_target {
    ($($contract:ty),+ $(,)?) => {$(
        impl $crate::access::EntryAccess for $contract {
            fn touches(
                params: &<$contract as $crate::contract::Contract>::Params,
            ) -> Vec<$crate::error::EntryTarget> {
                vec![params.target.clone()]
            }

            fn creates(
                _: &<$contract as $crate::contract::Contract>::Result,
            ) -> Vec<$crate::error::EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

macro_rules! makes_nothing {
    ($($contract:ty),+ $(,)?) => {$(
        impl $crate::access::JobAccess for $contract {
            fn creates_done(
                _: &<$contract as $crate::job::Job>::Done,
            ) -> Vec<$crate::error::EntryTarget> {
                Vec::new()
            }
        }
    )+};
}

pub(crate) use {makes_nothing, touches_nothing, touches_target};
