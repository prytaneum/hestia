use crate::bundle::{Bundle, BundleError, Catalogue, ModuleError, DEFAULT_ENTRY};
use crate::contribute::{self, ContributeError};
use crate::manifest::Manifest;
use crate::shape::Shape;

#[derive(Debug, thiserror::Error)]
pub enum AssembleError {
    #[error("it holds neither plugin.wasm nor ui/hestia.json")]
    Empty,
    #[error(transparent)]
    Contribution(#[from] ContributeError),
    #[error(transparent)]
    Bundle(#[from] BundleError),
    #[error(transparent)]
    Module(#[from] ModuleError),
    #[error("the UI entry '{0}' must be a UTF-8 text file of the bundle, beside ui/hestia.json")]
    UiEntry(String),
}

/// What a package's parts add up to: the one shape its grant derives from, the catalogue and the
/// entry its frame runs.
pub struct Assembled {
    pub shape: Shape,
    pub ui_entry: Option<String>,
    pub catalogue: Catalogue,
}

/// Every rule that ties the manifest, the component and the bundle together, which the registry
/// holds an installed package to and `hestia plugin check` holds a project to.
pub fn assemble(
    manifest: &Manifest,
    component: Option<Shape>,
    bundle: &Bundle,
) -> Result<Assembled, AssembleError> {
    let module = bundle.module()?;
    if component.is_none() && module.is_none() {
        return Err(AssembleError::Empty);
    }
    contribute::served(&manifest.contributes, module.as_ref(), component.is_some())?;
    if let Some(name) = bundle.unservable() {
        return Err(BundleError::Unservable(name.to_owned()).into());
    }
    match (
        module.as_ref().is_some_and(|module| module.frame),
        bundle.pages().next(),
    ) {
        (false, Some(page)) => return Err(ModuleError::FramePage(page.to_owned()).into()),
        (true, None) => return Err(ModuleError::FrameUnused.into()),
        _ => {}
    }
    let catalogue = bundle.catalogue(&manifest.default_locale)?;
    let mut shape = Shape::default();
    if let Some(module) = &module {
        module.agree(manifest.api.as_deref(), component.as_ref())?;
        shape = module.shape();
    }
    if let Some(component) = component {
        shape.imports.extend(component.imports);
        shape.exports.extend(component.exports);
    }
    let ui_entry = (module.is_some() || manifest.ui_entry.is_some())
        .then(|| {
            let entry = manifest.ui_entry.as_deref().unwrap_or(DEFAULT_ENTRY);
            let served = module.is_some()
                && bundle
                    .get(entry)
                    .is_some_and(|bytes| std::str::from_utf8(bytes).is_ok());
            match served {
                true => Ok(entry.to_owned()),
                false => Err(AssembleError::UiEntry(entry.to_owned())),
            }
        })
        .transpose()?;
    Ok(Assembled {
        shape,
        ui_entry,
        catalogue,
    })
}
