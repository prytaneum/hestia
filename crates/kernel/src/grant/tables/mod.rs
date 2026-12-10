//! The permission table of every package a plugin can import. They are kept apart from the code
//! that serves them, so the author's tooling derives the same grant the daemon does.

use super::Table;

pub mod content;
pub mod game;
pub mod instances;
pub mod kernel;
#[cfg(feature = "probe")]
pub mod probe;
pub mod servers;

/// The packages built-ins own, each under the name a built-in `provides`.
pub fn built_in() -> Vec<(&'static str, Table)> {
    #[allow(unused_mut)]
    let mut tables = vec![
        (instances::PACKAGE, instances::table()),
        (servers::PACKAGE, servers::table()),
        (content::PACKAGE, content::table()),
    ];
    #[cfg(feature = "probe")]
    tables.push((probe::PACKAGE, probe::table()));
    tables
}
