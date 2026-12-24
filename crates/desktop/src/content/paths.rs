use minecraft::content::ContentPaths;
use storage::Layout;

const CACHE: &str = "content";

pub fn paths(layout: &Layout) -> ContentPaths {
    ContentPaths {
        cache: layout.cache().join(CACHE),
        staging: layout.tmp(),
        keys: layout.keys(),
    }
}
