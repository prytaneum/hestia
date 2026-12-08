use kernel::{Bundle, Manifest, Shape, Table, KERNEL_PACKAGE};
use proto::plugin::Grant;

use super::entry;
use super::lock::{self, Lock};
use super::project::Source;

#[derive(Default)]
pub struct Analysis {
    pub manifest: Option<Manifest>,
    /// The component's and the bundle's together: the one grant derives from it.
    pub shape: Option<Shape>,
    pub api: Option<String>,
    pub grant: Option<Grant>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn analyze(
    table: &Table,
    manifest: &[u8],
    wasm: Option<&[u8]>,
    bundle: &Bundle,
    dev: bool,
) -> Analysis {
    let mut analysis = Analysis::default();
    match std::str::from_utf8(manifest)
        .map_err(|_| "plugin.toml is not UTF-8 text".to_owned())
        .and_then(|text| Manifest::parse(text).map_err(|error| error.to_string()))
    {
        Ok(parsed) => analysis.manifest = Some(parsed),
        Err(error) => analysis.errors.push(error),
    }
    let component = match wasm.map(Shape::read).transpose() {
        Ok(component) => Some(component),
        Err(error) => {
            analysis.errors.push(error.to_string());
            None
        }
    };
    let (Some(manifest), Some(component)) = (&analysis.manifest, component) else {
        return analysis;
    };
    match kernel::assemble(manifest, component, bundle) {
        Ok(assembled) => {
            let entry = assembled
                .ui_entry
                .as_deref()
                .and_then(|name| Some((name, bundle.get(name)?)));
            if let Some((name, bytes)) = entry {
                analysis.errors.extend(entry::problems(name, bytes));
            }
            analysis.shape = Some(assembled.shape);
        }
        Err(error) => {
            analysis.errors.push(error.to_string());
            return analysis;
        }
    }
    let Some(shape) = &analysis.shape else {
        return analysis;
    };
    analysis.api = api_of(shape).or_else(|| {
        bundle
            .module()
            .ok()
            .flatten()
            .and_then(|module| module.packages.get(KERNEL_PACKAGE).cloned())
    });
    match kernel::check_versions(table, manifest, shape, dev) {
        Ok(warnings) => {
            analysis.warnings = warnings
                .iter()
                .map(|warning| format!("{warning}: {}", warning.hint()))
                .collect()
        }
        Err(error) => analysis.errors.push(error.to_string()),
    }
    match kernel::derive_everywhere(table, manifest, shape) {
        Ok(grant) => analysis.grant = Some(grant),
        Err(error) => analysis.errors.push(error.to_string()),
    }
    analysis
}

pub fn api_of(shape: &Shape) -> Option<String> {
    shape
        .imports
        .iter()
        .chain(&shape.exports)
        .filter(|name| {
            name.strip_prefix(KERNEL_PACKAGE)
                .is_some_and(|rest| rest.starts_with('/'))
        })
        .find_map(|name| name.split_once('@').map(|(_, version)| version.to_owned()))
}

pub fn lock_of(analysis: &Analysis) -> Option<Lock> {
    let (manifest, grant, shape) = (
        analysis.manifest.as_ref()?,
        analysis.grant.as_ref()?,
        analysis.shape.as_ref()?,
    );
    Some(Lock::of(manifest, grant, shape, analysis.api.clone()))
}

pub fn review(table: &Table, source: &Source, dev: bool, update: bool) -> Analysis {
    let mut analysis = analyze(
        table,
        &source.manifest,
        source.wasm.as_deref(),
        &source.bundle,
        dev,
    );
    let Some(lock) = lock_of(&analysis) else {
        return analysis;
    };
    if update {
        if let Err(error) = lock::write(&source.dir, &lock) {
            analysis
                .errors
                .push(format!("cannot write plugin.grant: {error}"));
        }
    } else if let Some(mismatch) = lock::mismatch(&source.dir, &lock) {
        analysis.errors.push(mismatch);
    }
    analysis
}
