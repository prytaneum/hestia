mod bindings;
mod calls;
mod contract;
mod convert;
mod events;
mod exports;
mod host;
mod table;

use crate::builtin::{Builtin, Descriptor};

pub use super::reason::Vetoed;
/// The generated type behind `echo`, so a test can pin its serde shape against the wire codec.
pub use bindings::hestia::probe::read::Echoed as WitEchoed;
pub use calls::{ProbeCalls, Recorded};
pub use contract::{Build, Create, Echo, EchoParams, Echoed, EntryRef, Open, Shout};
pub use events::Hooked;
pub(crate) use exports::check_exports;
pub use exports::FILLER;
pub(crate) use host::link;
pub(crate) use table::table;

pub const ID: &str = "probe";
pub const PACKAGE: &str = "hestia:probe";

pub struct Probe;

impl Builtin for Probe {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: ID,
            name: "Probe",
            provides: Some(PACKAGE),
            ..Descriptor::default()
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
