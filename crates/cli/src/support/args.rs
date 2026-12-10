//! Reading arguments that name a file or a URL.

use anyhow::{Context, Result};

/// The daemon does not share this working directory, so paths are sent absolute.
pub fn canonical(path: &str) -> Result<String> {
    Ok(std::fs::canonicalize(path)
        .with_context(|| format!("cannot read {path}"))?
        .to_string_lossy()
        .into_owned())
}

pub fn is_url(reference: &str) -> bool {
    reference.starts_with("http://") || reference.starts_with("https://")
}
