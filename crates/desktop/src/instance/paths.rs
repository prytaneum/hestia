use minecraft::instance::InstancePaths;
use storage::Layout;

const CACHE: &str = "minecraft";

pub fn paths(layout: &Layout) -> InstancePaths {
    let meta = layout.meta();
    InstancePaths {
        instances: layout.instances(),
        versions: meta.versions(),
        libraries: meta.libraries(),
        assets: meta.assets(),
        natives: meta.natives(),
        cache: layout.cache().join(CACHE),
        staging: layout.tmp(),
    }
}
