//! One typed facade per domain, reached through `Client` accessors. The folders
//! mirror `proto`'s domains.

mod accounts;
mod content;
mod daemon;
mod entry;
mod instance;
mod java;
mod job;
mod plugin;
mod server;

pub use accounts::{Accounts, Skins};
pub use content::{Content, Modpack};
pub use daemon::{App, Cache, Config, Daemon, Host, Net};
pub use entry::{Entry, Process, ProcessEvent};
pub use instance::{Instance, LaunchOptions, Screenshot, Sync, Transfer};
pub use java::Java;
pub use job::Jobs;
pub use plugin::Plugin;
pub use server::{Files, Server, Tasks};
