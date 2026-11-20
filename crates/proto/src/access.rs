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
