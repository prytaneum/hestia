use std::collections::{BTreeMap, HashSet};

use common::schema::{self, Document, SchemaError};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::commands::name_ok;
use crate::grant::{release, Export, FRAME_ELEMENT, KERNEL_PACKAGE};
use crate::shape::Shape;

const PACKAGES_MAX: usize = 16;
const INTERFACES_MAX: usize = 256;

#[derive(Debug, thiserror::Error)]
pub enum ModuleError {
    #[error("ui/hestia.json is not valid: {0}")]
    Schema(#[from] SchemaError),
    #[error("ui/hestia.json ui '{0}' must be a version 0.y.z")]
    Ui(String),
    #[error("ui/hestia.json packages must name {KERNEL_PACKAGE} with a version")]
    NoKernel,
    #[error("ui/hestia.json lists more than {PACKAGES_MAX} packages")]
    TooManyPackages,
    #[error("ui/hestia.json package '{0}' must be `namespace:name` with a version x.y.z")]
    Package(String),
    #[error("ui/hestia.json lists more than {INTERFACES_MAX} interfaces and topics")]
    TooManyInterfaces,
    #[error("ui/hestia.json '{0}' must be `<package>/<interface>` of a package it lists, once")]
    Interface(String),
    #[error("ui/hestia.json '{0}' is not an interface Hestia provides")]
    Unknown(String),
    #[error("ui/hestia.json '{0}' is a hook, which only WASM code can implement")]
    Hook(String),
    #[error("ui/hestia.json '{0}' is a provider, which only WASM code can implement")]
    Provider(String),
    #[error("ui/hestia.json '{0}' is WASM-only: reach it through `request` or `run`")]
    WasmOnly(String),
    #[error("ui/hestia.json '{0}' is a topic, which `topics` lists, not `interfaces`")]
    TopicAsInterface(String),
    #[error("ui/hestia.json topic '{0}' is not an `on-` topic of a package")]
    Topic(String),
    #[error("ui/hestia.json registers '{0}' twice, or under an id that is not a plain name")]
    Registration(String),
    #[error("ui/hestia.json asks for frames with `frame`, not by listing '{0}'")]
    FrameListed(String),
    #[error("{0} is a page for a Frame, so ui/hestia.json must say `\"frame\": true`")]
    FramePage(String),
    #[error("ui/hestia.json says `\"frame\": true`, but assets/ holds no .html page for a Frame")]
    FrameUnused,
    #[error("{what} is {found}, but ui/hestia.json was built against {KERNEL_PACKAGE} {built}")]
    Api {
        what: String,
        found: String,
        built: String,
    },
}

/// Written by `@hestia/ui/vite`; read without running module code, so grants and the manifest
/// check stay static.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UiModule {
    pub ui: String,
    pub packages: BTreeMap<String, String>,
    #[serde(default)]
    pub interfaces: Vec<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub contributions: Registered,
    /// The module shows `assets/` pages in a `Frame`, which needs `ui:frame`.
    #[serde(default, skip_serializing_if = "is_off")]
    pub frame: bool,
}

fn is_off(value: &bool) -> bool {
    !*value
}

impl Document for UiModule {
    const NAME: &'static str = "ui/hestia.json";
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Registered {
    pub pages: Slotted,
    pub actions: Vec<String>,
    pub widgets: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Slotted {
    pub nav: Vec<String>,
    pub entry: Vec<String>,
    pub detail: Vec<String>,
}

fn kebab(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl UiModule {
    pub fn parse(bytes: &[u8]) -> Result<Self, ModuleError> {
        let value = serde_json::from_slice(bytes).map_err(|source| SchemaError::Malformed {
            document: Self::NAME,
            source,
        })?;
        let module: UiModule = schema::decode(value)?;
        module.validate()?;
        Ok(module)
    }

    fn validate(&self) -> Result<(), ModuleError> {
        let plain = |version: &str| Version::parse(version).is_ok_and(|v| v.pre.is_empty());
        if !Version::parse(&self.ui).is_ok_and(|v| v.major == 0 && v.pre.is_empty()) {
            return Err(ModuleError::Ui(self.ui.clone()));
        }
        let package_ok = |(name, version): (&String, &String)| {
            name.split_once(':')
                .is_some_and(|(space, name)| kebab(space) && kebab(name))
                && plain(version)
        };
        if !self.packages.contains_key(KERNEL_PACKAGE) {
            return Err(ModuleError::NoKernel);
        }
        if self.packages.len() > PACKAGES_MAX {
            return Err(ModuleError::TooManyPackages);
        }
        if let Some((name, _)) = self.packages.iter().find(|entry| !package_ok(*entry)) {
            return Err(ModuleError::Package(name.clone()));
        }
        if self.interfaces.len() + self.topics.len() > INTERFACES_MAX {
            return Err(ModuleError::TooManyInterfaces);
        }
        let table = crate::table();
        let mut seen = HashSet::new();
        let named = self
            .interfaces
            .iter()
            .map(|name| (name, false))
            .chain(self.topics.iter().map(|name| (name, true)));
        for (name, topic) in named {
            if name == FRAME_ELEMENT {
                return Err(ModuleError::FrameListed(name.clone()));
            }
            let listed = name.split_once('/').is_some_and(|(package, interface)| {
                self.packages.contains_key(package) && kebab(interface)
            });
            if !listed || !seen.insert(name) {
                return Err(ModuleError::Interface(name.clone()));
            }
            if !table.interfaces().any(|known| known == name) {
                return Err(ModuleError::Unknown(name.clone()));
            }
            let own = name.clone();
            let refused = match (topic, table.export_of(name)) {
                (true, Some(Export::Topic)) => None,
                (true, _) => Some(ModuleError::Topic(own)),
                (false, Some(Export::Hook)) => Some(ModuleError::Hook(own)),
                (false, Some(Export::Provider)) => Some(ModuleError::Provider(own)),
                (false, Some(Export::Topic)) => Some(ModuleError::TopicAsInterface(own)),
                (false, None) if table.is_wasm_only(name) => Some(ModuleError::WasmOnly(own)),
                (false, None) => None,
            };
            if let Some(error) = refused {
                return Err(error);
            }
        }
        let pages = &self.contributions.pages;
        for ids in [
            &pages.nav,
            &pages.entry,
            &pages.detail,
            &self.contributions.actions,
            &self.contributions.widgets,
        ] {
            let mut seen = HashSet::new();
            if let Some(id) = ids.iter().find(|id| !name_ok(id) || !seen.insert(*id)) {
                return Err(ModuleError::Registration(id.clone()));
            }
        }
        Ok(())
    }

    pub fn shape(&self) -> Shape {
        Shape {
            imports: self
                .interfaces
                .iter()
                .chain(&self.topics)
                .filter_map(|name| {
                    let (package, _) = name.split_once('/')?;
                    Some(format!("{name}@{}", self.packages.get(package)?))
                })
                .chain(self.frame.then(|| format!("{FRAME_ELEMENT}@{}", self.ui)))
                .collect(),
            exports: Vec::new(),
        }
    }

    pub fn agree(
        &self,
        manifest_api: Option<&str>,
        component: Option<&Shape>,
    ) -> Result<(), ModuleError> {
        let built = self
            .packages
            .get(KERNEL_PACKAGE)
            .ok_or(ModuleError::NoKernel)?;
        let Ok(built_version) = Version::parse(built) else {
            return Err(ModuleError::Package(KERNEL_PACKAGE.to_owned()));
        };
        let kernel_names = component
            .into_iter()
            .flat_map(|shape| shape.imports.iter().chain(&shape.exports))
            .filter(|name| name.starts_with(&format!("{KERNEL_PACKAGE}/")))
            .filter_map(|name| name.split_once('@'))
            .map(|(name, version)| (name.to_owned(), version));
        let named = manifest_api
            .map(|api| ("plugin.toml api".to_owned(), api))
            .into_iter()
            .chain(kernel_names);
        for (what, found) in named {
            if Version::parse(found).is_ok_and(|v| release(&v) != release(&built_version)) {
                return Err(ModuleError::Api {
                    what,
                    found: found.to_owned(),
                    built: built.clone(),
                });
            }
        }
        Ok(())
    }
}
