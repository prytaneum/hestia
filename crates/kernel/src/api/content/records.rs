use proto::content::ContentKind;
use proto::minecraft::Edition;
use proto::provider::pack::PackInfo;

#[derive(Debug, Clone)]
pub struct SourceDecl {
    pub id: String,
    pub name: String,
    pub kinds: Vec<ContentKind>,
    pub editions: Vec<Edition>,
}

#[derive(Debug, Clone)]
pub struct UrlRef {
    pub project: String,
    pub version: Option<String>,
    pub kind: Option<ContentKind>,
}

#[derive(Debug, Clone)]
pub struct PackDecl {
    pub id: String,
    pub info: PackInfo,
}
