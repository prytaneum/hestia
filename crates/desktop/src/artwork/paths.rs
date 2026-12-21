use std::path::PathBuf;

use storage::Layout;

const CACHE: &str = "artwork";

pub fn cache(layout: &Layout) -> PathBuf {
    layout.cache().join(CACHE)
}
