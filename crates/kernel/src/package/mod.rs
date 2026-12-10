//! What a package carries and how it is read: the component's shape, the bundle and its module
//! and catalogues, the icon and the readme, put together by [`assemble`](assemble()).

mod assemble;
mod bundle;
mod catalogue;
pub mod icon;
mod module;
pub mod readme;
mod shape;

pub use assemble::{assemble, AssembleError, Assembled};
pub use bundle::{
    is_page, is_script, Bundle, BundleError, BUNDLE_MAX, BUNDLE_MEMBERS_MAX, DEFAULT_ENTRY, MODULE,
};
pub use catalogue::{is_locale, Catalogue, CatalogueError};
pub use icon::{Icon, IconError};
pub use module::{ModuleError, Registered, Slotted, UiModule};
pub use readme::{Readme, ReadmeError};
pub use shape::{Shape, ShapeError};
