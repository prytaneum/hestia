//! What the launcher knows about Minecraft itself: how versions are named, how
//! manifest rules apply, how a launch is put together, how a server is spoken to
//! and how the game's files read. It holds no launcher state and fetches nothing
//! from upstream; whatever depends on the machine or the user is passed in.

pub mod artifact;
pub mod data;
pub mod launch;
pub mod loaders;
pub mod log4j;
pub mod meta;
pub mod protocol;
pub mod rules;
pub mod version;
