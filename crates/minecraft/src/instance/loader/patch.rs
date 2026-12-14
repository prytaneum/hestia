use crate::instance::meta::{Arguments, Library};

#[derive(Debug, Clone)]
pub(crate) struct VersionPatch {
    pub id: String,
    pub main_class: Option<String>,
    pub minecraft_arguments: Option<String>,
    pub arguments: Arguments,
    pub libraries: Vec<Library>,
}
