use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use syn::{Item, Visibility};

pub struct Source {
    /// The top-level module the file belongs to; `lib` for the crate root.
    pub module: String,
    /// Whether the file's items live below `proto::<module>`, in a `pub mod` of its own.
    pub nested: bool,
    pub items: Vec<Item>,
}

/// Every file of the crate rooted at `src`, found by following its `mod` declarations.
pub fn load(src: &Path) -> Result<Vec<Source>> {
    let mut sources = Vec::new();
    visit(
        &src.join("lib.rs"),
        src,
        "lib".into(),
        false,
        true,
        &mut sources,
    )?;
    Ok(sources)
}

fn visit(
    file: &Path,
    children: &Path,
    module: String,
    nested: bool,
    root: bool,
    sources: &mut Vec<Source>,
) -> Result<()> {
    let text = fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    let items = syn::parse_file(&text)
        .with_context(|| format!("parsing {}", file.display()))?
        .items;
    for item in &items {
        let Item::Mod(child) = item else { continue };
        if child.content.is_some() || is_test(child) {
            continue;
        }
        let name = child.ident.to_string();
        let flat = children.join(format!("{name}.rs"));
        let path = if flat.exists() {
            flat
        } else {
            children.join(&name).join("mod.rs")
        };
        let own_namespace = !root && matches!(child.vis, Visibility::Public(_));
        visit(
            &path,
            &children.join(&name),
            if root { name.clone() } else { module.clone() },
            nested || own_namespace,
            false,
            sources,
        )?;
    }
    sources.push(Source {
        module,
        nested,
        items,
    });
    Ok(())
}

pub fn is_test(module: &syn::ItemMod) -> bool {
    module.attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<syn::Ident>()
                .is_ok_and(|flag| flag == "test")
    })
}
