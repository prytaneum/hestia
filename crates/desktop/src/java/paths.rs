use minecraft::java::JavaPaths;
use storage::Layout;

const CACHE: &str = "java";

pub fn paths(layout: &Layout) -> JavaPaths {
    JavaPaths {
        root: layout.java(),
        cache: layout.cache().join(CACHE),
        staging: layout.tmp(),
    }
}
