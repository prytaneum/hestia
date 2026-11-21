use proto::content::ContentKind;
use proto::minecraft::Edition;
use proto::provider::pack::PackInfo;

/// What a content source says of itself; the host offers it as `<plugin>.<id>`.
#[derive(Debug, Clone)]
pub struct SourceDecl {
    pub id: String,
    pub name: String,
    pub kinds: Vec<ContentKind>,
    pub editions: Vec<Edition>,
}

/// A project reference a source found in a page URL.
#[derive(Debug, Clone)]
pub struct UrlRef {
    pub project: String,
    pub version: Option<String>,
    pub kind: Option<ContentKind>,
}

/// A modpack format a plugin offers, its `id` local to the plugin.
#[derive(Debug, Clone)]
pub struct PackDecl {
    pub id: String,
    pub info: PackInfo,
}
