//! The JSON a UI module exchanges with the daemon for a WIT value.
//!
//! | WIT                          | JSON                                                    |
//! |------------------------------|---------------------------------------------------------|
//! | `bool`, `u8..u32`, `s8..s32`, `f32`, `f64` | the JSON number or boolean               |
//! | `u64`, `s64`                 | a canonical decimal string                              |
//! | `char`, `string`             | a string                                                |
//! | `list<u8>`                   | padded standard base64                                  |
//! | `list<T>`, `tuple<..>`       | an array                                                |
//! | `option<T>`                  | `null` for none (`option<option<T>>` is not supported)  |
//! | `record`                     | an object keyed in camelCase                            |
//! | `enum`                       | the kebab-case case name                                |
//! | `variant`, `result`          | `{ "tag": <kebab-case name>, "val": .. }`, `val` only for a case with a payload; a `result` tags `ok` and `err` |
//!
//! A function's own `result<T, plugin-error>` is not a value on the wire: success is `T` and
//! failure is the `plugin-error`. `resource`, `flags`, `stream` and `future` do not cross.
//!
//! Values are held in serde's shape of the generated bindings; this module converts between that
//! shape and the JSON above.

mod codec;
mod table;

use std::sync::OnceLock;

pub use crate::api::dispatches;
pub use codec::WireError;
pub use table::{Case, Def, Field, Function, Table, Topic, Type};

/// What a UI module may call and subscribe to: every interface of a package table that is
/// imported and not WASM-only. Generated from the WIT by `crates/kernel/tests/wire.rs`.
pub fn ui() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("ui.json")).expect("ui.json is the generated table")
    })
}
