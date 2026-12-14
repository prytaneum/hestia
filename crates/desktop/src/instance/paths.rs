use minecraft::instance::InstancePaths;
use storage::Layout;

pub fn paths(layout: &Layout) -> InstancePaths {
    InstancePaths {
        instances: layout.instances(),
        staging: layout.tmp(),
    }
}
