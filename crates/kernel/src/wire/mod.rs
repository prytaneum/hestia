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
//! The daemon holds each value in serde's own shape of the generated bindings (the sandbox
//! derives `Serialize` and `Deserialize` on them); this module converts between that shape and
//! the one above, driven by a [`Table`] generated from the WIT.

mod codec;
mod table;

pub use codec::WireError;
pub use table::{Case, Def, Field, Function, Table, Topic, Type};
