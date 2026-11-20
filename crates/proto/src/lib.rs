//! Wire contracts + domain types shared by both sides of the socket. Pure data:
//! no I/O, no async. `serde` derive is the marshalling layer.

pub mod access;
pub mod accounts;
pub mod app;
pub mod backup;
pub mod cache;
pub mod change;
pub mod config;
pub mod content;
pub mod contract;
pub mod daemon;
pub mod download;
pub mod entry;
pub mod error;
pub mod events;
pub mod files;
pub mod glob;
pub mod health;

pub mod host;
pub mod icon;
pub mod image;
pub mod instance;
pub mod java;
pub mod job;
pub mod keys;
pub mod minecraft;
pub mod modpack;
pub mod naming;
pub mod net;
pub mod platform;
pub mod plugin;
pub mod process;
pub mod profile;
pub mod provider;
pub mod reach;

pub mod rules;
pub mod screenshot;
pub mod server;
mod serving;
pub mod skins;
pub mod sync;
pub mod tasks;
pub mod transfer;

pub mod warning;

pub use contract::{Contract, Empty, Topic};
