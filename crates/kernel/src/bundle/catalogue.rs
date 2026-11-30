use std::collections::HashMap;

use super::Bundle;

const TAG_MAX: usize = 35;

#[derive(Debug, thiserror::Error)]
pub enum CatalogueError {
    #[error("plugin.toml's default_locale is '{0}', but messages/ holds no {0}.json")]
    MissingDefault(String),
    #[error("messages/{file} is not a JSON object of text: {detail}")]
    Malformed { file: String, detail: String },
}

/// Checks the form of a BCP 47 tag, not the registry.
pub fn is_locale(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let language = parts.next().unwrap_or_default();
    tag.len() <= TAG_MAX
        && (2..=3).contains(&language.len())
        && language.bytes().all(|byte| byte.is_ascii_alphabetic())
        && parts.all(|part| {
            (1..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
}

/// `messages/<locale>.json` of a package: a flat object of key to template. Locales compare
/// without regard to case.
#[derive(Debug, Default, Clone)]
pub struct Catalogue {
    default: String,
    locales: HashMap<String, HashMap<String, String>>,
}

impl Catalogue {
    pub(super) fn read(bundle: &Bundle, default_locale: &str) -> Result<Self, CatalogueError> {
        let mut locales = HashMap::new();
        for (name, bytes) in bundle.members() {
            let Some(file) = name.strip_prefix("messages/") else {
                continue;
            };
            let locale = file.strip_suffix(".json").unwrap_or(file);
            let texts: HashMap<String, String> =
                serde_json::from_slice(bytes).map_err(|error| CatalogueError::Malformed {
                    file: file.to_owned(),
                    detail: error.to_string(),
                })?;
            locales.insert(locale.to_ascii_lowercase(), texts);
        }
        let default = default_locale.to_ascii_lowercase();
        if !locales.is_empty() && !locales.contains_key(&default) {
            return Err(CatalogueError::MissingDefault(default_locale.to_owned()));
        }
        Ok(Catalogue { default, locales })
    }

    /// The template of `key` in `locale`, else in the default locale; `None` when neither has it.
    pub fn text(&self, locale: Option<&str>, key: &str) -> Option<&str> {
        locale
            .and_then(|locale| self.locales.get(&locale.to_ascii_lowercase()))
            .and_then(|texts| texts.get(key))
            .or_else(|| self.locales.get(&self.default)?.get(key))
            .map(String::as_str)
    }
}
