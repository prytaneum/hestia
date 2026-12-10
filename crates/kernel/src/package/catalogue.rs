use std::collections::HashMap;

use super::bundle::Bundle;

const TAG_MAX: usize = 35;

#[derive(Debug, thiserror::Error)]
pub enum CatalogueError {
    #[error("plugin.toml's default_locale is '{0}', but messages/ holds no {0}.json")]
    MissingDefault(String),
    #[error("messages/{file} is not a JSON object of text: {detail}")]
    Malformed { file: String, detail: String },
}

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

fn truncations(locale: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(locale);
    std::iter::from_fn(move || {
        let tag = rest?;
        rest = tag.rsplit_once('-').map(|(head, _)| head);
        Some(tag)
    })
}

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

    /// RFC 4647 lookup: the exact tag, then the tag with trailing subtags dropped one at a time
    /// (`de-DE` finds `de`), then the default locale.
    pub fn text(&self, locale: Option<&str>, key: &str) -> Option<&str> {
        let locale = locale.unwrap_or_default().to_ascii_lowercase();
        let found = truncations(&locale)
            .chain([self.default.as_str()])
            .find_map(|tag| self.locales.get(tag)?.get(key));
        found.map(String::as_str)
    }

    pub fn default_locale(&self) -> &str {
        &self.default
    }

    /// The tag `locale` resolves to by the rule of `text`, with its texts; the default locale
    /// when nothing closer exists.
    pub fn texts(&self, locale: &str) -> (&str, Option<&HashMap<String, String>>) {
        let locale = locale.to_ascii_lowercase();
        let found = truncations(&locale)
            .find_map(|tag| self.locales.get_key_value(tag))
            .or_else(|| self.locales.get_key_value(&self.default));
        match found {
            Some((tag, texts)) => (tag, Some(texts)),
            None => (&self.default, None),
        }
    }
}
