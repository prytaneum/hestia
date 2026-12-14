use super::LoaderKind;
use crate::instance::meta::VersionInfo;

#[derive(Debug, Clone)]
pub(crate) struct ResolvedVersion {
    pub id: String,
    pub game: String,
    pub info: VersionInfo,
}

impl ResolvedVersion {
    pub(crate) fn compose_id(game: &str, loader: LoaderKind, version: Option<&str>) -> String {
        match (loader, version) {
            (LoaderKind::Vanilla, _) | (_, None) => game.to_owned(),
            (loader, Some(version)) => format!("{game}-{loader}-{version}"),
        }
    }
}
