//! Wire contracts + domain types shared by both sides of the socket. Pure data:
//! no I/O, no async. `serde` derive is the marshalling layer.

pub mod accounts;
pub mod content;
pub mod daemon;
pub mod entry;
pub mod error;
pub mod game;
pub mod instance;
pub mod plugin;
pub mod server;
pub mod warning;
pub mod wire;

pub use wire::{Contract, Empty, Topic};
