use minecraft::game::GamePaths;
use storage::Layout;

const CACHE: &str = "minecraft";

pub fn paths(layout: &Layout) -> GamePaths {
    let meta = layout.meta();
    GamePaths {
        versions: meta.versions(),
        libraries: meta.libraries(),
        assets: meta.assets(),
        natives: meta.natives(),
        cache: layout.cache().join(CACHE),
        staging: layout.tmp(),
    }
}
