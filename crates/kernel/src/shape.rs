use wasmparser::{ComponentExternName, Encoding, Parser, Payload};

/// Read from the top-level sections without compiling anything.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub imports: Vec<String>,
    pub exports: Vec<String>,
    /// The UI module draws `Frame` pages, a use that is no interface and so asks for `ui:frame`
    /// on its own.
    pub frame: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ShapeError {
    #[error("plugin.wasm is not a WebAssembly component: {0}")]
    Malformed(#[from] wasmparser::BinaryReaderError),
    #[error("plugin.wasm is a core module, not a component")]
    NotAComponent,
    #[error("'{0}' names an interface under another label, which Hestia does not link")]
    Implements(String),
}

impl Shape {
    pub fn read(wasm: &[u8]) -> Result<Self, ShapeError> {
        let mut shape = Shape::default();
        let mut depth = 0usize;
        for payload in Parser::new(0).parse_all(wasm) {
            match payload? {
                Payload::Version { encoding, .. } if depth == 0 => {
                    if encoding != Encoding::Component {
                        return Err(ShapeError::NotAComponent);
                    }
                }
                Payload::ModuleSection { .. } | Payload::ComponentSection { .. } => depth += 1,
                Payload::End(_) => depth = depth.saturating_sub(1),
                Payload::ComponentImportSection(reader) if depth == 0 => {
                    for import in reader {
                        shape.imports.push(full_name(&import?.name)?);
                    }
                }
                Payload::ComponentExportSection(reader) if depth == 0 => {
                    for export in reader {
                        shape.exports.push(full_name(&export?.name)?);
                    }
                }
                _ => {}
            }
        }
        Ok(shape)
    }
}

fn full_name(name: &ComponentExternName<'_>) -> Result<String, ShapeError> {
    match name.implements {
        Some(_) => Err(ShapeError::Implements(name.name.to_owned())),
        None => Ok(name.full_name().into_owned()),
    }
}
