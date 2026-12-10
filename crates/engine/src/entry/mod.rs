//! What servers and instances share as directories on disk: the record store,
//! the icon, the game directory tree and the footprint.

mod files;
pub(crate) mod icon;
mod store;
pub(crate) mod usage;

pub use files::FileTree;
pub(crate) use store::{
    allocate_id, dir_name, name_taken, read_record, record_path, write_record, Entry, Store,
};
