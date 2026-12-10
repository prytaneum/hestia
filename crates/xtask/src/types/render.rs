//! How a Rust type in a contract reads in TypeScript.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use anyhow::{bail, Result};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Expr, ExprLit, Fields, GenericArgument, Item, Lit, Meta, PathArguments, Token, Type,
    Visibility,
};

use super::sources::Source;

#[derive(Clone)]
struct Field<'a> {
    key: String,
    ty: &'a Type,
    flatten: bool,
}

pub struct Types<'a> {
    generated: PathBuf,
    /// The generated types named so far.
    pub imports: BTreeSet<String>,
    /// Structs with a container `#[serde(default)]`: a caller may leave any field out.
    partial: HashSet<String>,
    fields: HashMap<String, Vec<Field<'a>>>,
}

impl<'a> Types<'a> {
    pub fn new(sources: &'a [Source], generated: PathBuf) -> Result<Self> {
        let mut partial = HashSet::new();
        let mut fields = HashMap::new();
        for item in sources.iter().flat_map(|source| &source.items) {
            let Item::Struct(item) = item else { continue };
            if !matches!(item.vis, Visibility::Public(_)) {
                continue;
            }
            let name = item.ident.to_string();
            if serde(&item.attrs)?
                .iter()
                .any(|meta| meta.path().is_ident("default"))
            {
                partial.insert(name.clone());
            }
            let Fields::Named(named) = &item.fields else {
                continue;
            };
            if !item.generics.params.is_empty() {
                continue;
            }
            let mut public = Vec::new();
            for field in &named.named {
                let (Visibility::Public(_), Some(ident)) = (&field.vis, &field.ident) else {
                    continue;
                };
                let metas = serde(&field.attrs)?;
                let rename = metas.iter().find_map(|meta| match meta {
                    Meta::NameValue(pair) if pair.path.is_ident("rename") => match &pair.value {
                        Expr::Lit(ExprLit {
                            lit: Lit::Str(name),
                            ..
                        }) => Some(name.value()),
                        _ => None,
                    },
                    _ => None,
                });
                public.push(Field {
                    key: rename.unwrap_or_else(|| camel(&ident.to_string())),
                    ty: &field.ty,
                    flatten: metas.iter().any(|meta| meta.path().is_ident("flatten")),
                });
            }
            fields.insert(name, public);
        }
        Ok(Self {
            generated,
            imports: BTreeSet::new(),
            partial,
            fields,
        })
    }

    /// A type as the daemon sends it.
    pub fn render(&mut self, ty: &Type, at: &str) -> Result<String> {
        if matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty()) {
            return Ok("null".into());
        }
        if let Some((wrapper, inner)) = wrapped(ty) {
            let inner = self.render(inner, at)?;
            return Ok(wrapper.render(&inner));
        }
        let Some((segments, name)) = plain(ty) else {
            bail!("{at}: cannot translate this type");
        };
        let primitive = match segments.as_str() {
            "String" => Some("string"),
            "bool" => Some("boolean"),
            "Value" | "serde_json::Value" => Some("unknown"),
            "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize"
            | "f32" | "f64" => Some("number"),
            _ => None,
        };
        match primitive {
            Some(primitive) => Ok(primitive.into()),
            None if name.starts_with(|first: char| first.is_ascii_uppercase()) => {
                self.import(&name, at)
            }
            None => bail!("{at}: cannot translate `{segments}`"),
        }
    }

    /// A type as a caller sends it, where `#[serde(default)]` lets fields be left out.
    pub fn params(&mut self, ty: &Type, at: &str) -> Result<String> {
        let rendered = self.render(ty, at)?;
        match plain(ty) {
            Some((_, name)) if self.partial.contains(&name) => self.partial_of(&name, at),
            _ => Ok(rendered),
        }
    }

    fn import(&mut self, name: &str, at: &str) -> Result<String> {
        if !self.generated.join(format!("{name}.ts")).exists() {
            bail!("{at}: `{name}` has no generated TypeScript type");
        }
        self.imports.insert(name.into());
        Ok(name.into())
    }

    fn partial_of(&mut self, name: &str, at: &str) -> Result<String> {
        let rendered = format!("Partial<{}>", self.import(name, at)?);
        let nested = self.overrides(name, at)?;
        if nested.is_empty() {
            return Ok(rendered);
        }
        let omitted: Vec<_> = nested.iter().map(|(key, _)| format!("\"{key}\"")).collect();
        let props: Vec<_> = nested
            .iter()
            .map(|(key, ts)| format!("\"{key}\"?: {ts}"))
            .collect();
        Ok(format!(
            "Omit<{rendered}, {}> & {{ {} }}",
            omitted.join(" | "),
            props.join("; ")
        ))
    }

    /// The fields of `name` that are themselves partial, in declaration order.
    fn overrides(&mut self, name: &str, at: &str) -> Result<Vec<(String, String)>> {
        let mut found: Vec<(String, String)> = Vec::new();
        for field in self.fields.get(name).cloned().unwrap_or_default() {
            let entries = if field.flatten {
                match plain(field.ty) {
                    Some((_, flattened)) => self.overrides(&flattened, at)?,
                    None => Vec::new(),
                }
            } else {
                let ty = match wrapped(field.ty) {
                    Some((Wrapper::Option, inner)) => inner,
                    _ => field.ty,
                };
                match self.lenient(ty, at)? {
                    Some(ts) => vec![(field.key, ts)],
                    None => Vec::new(),
                }
            };
            for (key, ts) in entries {
                match found.iter_mut().find(|(known, _)| *known == key) {
                    Some(entry) => entry.1 = ts,
                    None => found.push((key, ts)),
                }
            }
        }
        Ok(found)
    }

    fn lenient(&mut self, ty: &Type, at: &str) -> Result<Option<String>> {
        if let Some((wrapper, inner)) = wrapped(ty) {
            let inner = self.lenient(inner, at)?;
            return Ok(inner.map(|inner| wrapper.render(&inner)));
        }
        match plain(ty) {
            Some((_, name)) if self.partial.contains(&name) => self.partial_of(&name, at).map(Some),
            _ => Ok(None),
        }
    }
}

#[derive(Clone, Copy)]
enum Wrapper {
    Vec,
    Option,
}

impl Wrapper {
    fn render(self, inner: &str) -> String {
        match self {
            Self::Vec => format!("Array<{inner}>"),
            Self::Option => format!("{inner} | null"),
        }
    }
}

fn wrapped(ty: &Type) -> Option<(Wrapper, &Type)> {
    let Type::Path(path) = ty else { return None };
    if path.path.segments.len() != 1 {
        return None;
    }
    let segment = &path.path.segments[0];
    let wrapper = match segment.ident.to_string().as_str() {
        "Vec" => Wrapper::Vec,
        "Option" => Wrapper::Option,
        _ => return None,
    };
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(inner) if args.args.len() == 1 => Some((wrapper, inner)),
        _ => None,
    }
}

/// A path without generic arguments, as written and as its last segment.
fn plain(ty: &Type) -> Option<(String, String)> {
    let Type::Path(path) = ty else { return None };
    if path.qself.is_some() || path.path.segments.iter().any(|s| !s.arguments.is_none()) {
        return None;
    }
    let segments: Vec<_> = path
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let name = segments.last()?.clone();
    Some((segments.join("::"), name))
}

fn serde(attrs: &[Attribute]) -> Result<Vec<Meta>> {
    let mut metas = Vec::new();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        metas.extend(attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?);
    }
    Ok(metas)
}

fn camel(snake: &str) -> String {
    let mut words = snake.split('_');
    let mut camel = words.next().unwrap_or_default().to_string();
    for word in words {
        let mut letters = word.chars();
        if let Some(first) = letters.next() {
            camel.push(first.to_ascii_uppercase());
            camel.extend(letters);
        }
    }
    camel
}
