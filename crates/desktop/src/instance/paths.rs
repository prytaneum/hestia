use minecraft::instance::InstancePaths;
use storage::Layout;

const THUMBNAILS: &str = "screenshots";

pub fn paths(layout: &Layout) -> InstancePaths {
    InstancePaths {
        instances: layout.instances(),
        staging: layout.tmp(),
        thumbnails: layout.cache().join(THUMBNAILS),
    }
}
