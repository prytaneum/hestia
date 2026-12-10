//! `channels.ts`: the call, job and event tables, read from the `Contract`, `Job` and
//! `Topic` impls.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use anyhow::{anyhow, bail, Context, Result};
use syn::{BinOp, Expr, ExprLit, ImplItem, Item, ItemImpl, Lit, PathArguments, Type, Visibility};

use crate::sources::{is_test, Source};
use crate::types::Types;

#[derive(Default)]
struct Tables {
    channels: BTreeMap<String, (String, String)>,
    timeouts: BTreeMap<String, u64>,
    /// Contract type name to channel.
    contracts: HashMap<String, String>,
    /// Contract type name to progress and done.
    jobs: BTreeMap<String, (String, String)>,
    /// Topic to payload type name, and whether that type is generic.
    topics: BTreeMap<String, (String, bool)>,
}

pub fn generate(sources: &[Source], out: &Path) -> Result<()> {
    let mut types = Types::new(sources, out.join("generated"))?;
    let mut tables = Tables::default();
    for source in sources {
        let items = flatten(&source.items)?;
        let consts: HashMap<_, _> = items
            .iter()
            .filter_map(|item| match item {
                Item::Const(item) if matches!(item.vis, Visibility::Public(_)) => {
                    Some((item.ident.to_string(), literal(&item.expr)?))
                }
                _ => None,
            })
            .collect();
        for item in items {
            let Item::Impl(item) = item else { continue };
            let Some((_, path, _)) = &item.trait_ else {
                continue;
            };
            let Some(kind) = path.segments.last().map(|s| s.ident.to_string()) else {
                continue;
            };
            if !matches!(kind.as_str(), "Contract" | "Job" | "Topic") {
                continue;
            }
            let (name, generic) = self_type(item)?;
            let at = format!("{}::{name}", source.module);
            match kind.as_str() {
                "Contract" => tables.contract(item, name, &at, &mut types)?,
                "Job" => {
                    let progress = types.render(assoc(item, "Progress", &at)?, &at)?;
                    let done = types.render(assoc(item, "Done", &at)?, &at)?;
                    tables.jobs.insert(name, (progress, done));
                }
                _ => tables.topic(item, name, generic, &at, &consts)?,
            }
        }
    }
    tables.write(types, &out.join("channels.ts"))
}

impl Tables {
    fn contract(
        &mut self,
        item: &ItemImpl,
        name: String,
        at: &str,
        types: &mut Types,
    ) -> Result<()> {
        let channel = constant(item, "CHANNEL")
            .and_then(literal)
            .with_context(|| format!("{at}: no literal CHANNEL"))?;
        let params = types.params(assoc(item, "Params", at)?, at)?;
        let result = types.render(assoc(item, "Result", at)?, at)?;
        if self
            .channels
            .insert(channel.clone(), (params, result))
            .is_some()
        {
            bail!("{at}: duplicate channel `{channel}`");
        }
        if let Some(timeout) = constant(item, "TIMEOUT") {
            let seconds = seconds(timeout).with_context(|| {
                format!("{at}: TIMEOUT must be `Duration::from_secs(<int> [* <int>]…)`")
            })?;
            self.timeouts.insert(channel.clone(), seconds * 1000);
        }
        if self.contracts.insert(name, channel).is_some() {
            bail!("{at}: another contract already has this type name");
        }
        Ok(())
    }

    fn topic(
        &mut self,
        item: &ItemImpl,
        name: String,
        generic: bool,
        at: &str,
        consts: &HashMap<String, String>,
    ) -> Result<()> {
        let value = constant(item, "TOPIC").with_context(|| format!("{at}: no TOPIC"))?;
        let topic = literal(value)
            .or_else(|| match value {
                Expr::Path(path) => consts.get(&path.path.get_ident()?.to_string()).cloned(),
                _ => None,
            })
            .with_context(|| format!("{at}: TOPIC is neither a literal nor a const here"))?;
        if self.topics.insert(topic.clone(), (name, generic)).is_some() {
            bail!("{at}: duplicate topic `{topic}`");
        }
        Ok(())
    }

    fn write(self, mut types: Types, file: &Path) -> Result<()> {
        let mut jobs = BTreeMap::new();
        for (name, payload) in self.jobs {
            let channel = self
                .contracts
                .get(&name)
                .ok_or_else(|| anyhow!("{name}: `impl Job` without an `impl Contract`"))?;
            jobs.insert(channel, payload);
        }

        let mut topics = Vec::new();
        for (topic, (name, generic)) in &self.topics {
            let payload = if !generic {
                let ty: Type = syn::parse_str(name)?;
                types.render(&ty, name)?
            } else if name == "JobEvent" {
                "JobEvents".into()
            } else {
                bail!("{name}: a generic topic payload is only known for JobEvent");
            };
            topics.push(format!("  \"{topic}\": {payload};"));
        }

        let mut out = vec![
            "// Generated by scripts/gen-types.sh from the `impl Contract` blocks in crates/proto — do not edit.".to_string(),
        ];
        out.extend(
            types
                .imports
                .iter()
                .map(|name| format!("import type {{ {name} }} from \"./generated/{name}\";")),
        );
        out.push("import type { JobEvent } from \"./generated/JobEvent\";".into());
        out.push(String::new());
        out.push("export interface Channels {".into());
        out.extend(self.channels.iter().map(|(key, (params, result))| {
            format!("  \"{key}\": {{ params: {params}; result: {result} }};")
        }));
        out.push("}".into());
        out.push(String::new());
        out.push("export interface Jobs {".into());
        out.extend(jobs.iter().map(|(key, (progress, done))| {
            format!("  \"{key}\": {{ progress: {progress}; done: {done} }};")
        }));
        out.push("}".into());
        out.push(String::new());
        out.push("export type JobEvents = {".into());
        out.push(
            "  [K in keyof Jobs]: JobEvent<Jobs[K]['progress'], Jobs[K]['done']> & { channel: K };"
                .into(),
        );
        out.push("}[keyof Jobs];".into());
        out.push(String::new());
        out.push("export interface Topics {".into());
        let topic_count = topics.len();
        out.extend(topics);
        out.push("}".into());
        out.push(String::new());
        out.push("export const TIMEOUTS: Partial<Record<keyof Channels, number>> = {".into());
        out.extend(
            self.timeouts
                .iter()
                .map(|(key, ms)| format!("  \"{key}\": {ms},")),
        );
        out.push("};".into());
        fs::write(file, out.join("\n") + "\n")?;
        println!(
            "wrote channels.ts: {} channels, {} jobs, {topic_count} topics",
            self.channels.len(),
            jobs.len()
        );
        Ok(())
    }
}

/// The items of a file with those of its inline modules, test modules left out. A macro that
/// writes a contract would be invisible here, so one is refused rather than skipped.
fn flatten(items: &[Item]) -> Result<Vec<&Item>> {
    let mut flat = Vec::new();
    for item in items {
        match item {
            Item::Mod(module) => {
                if let (Some((_, inner)), false) = (&module.content, is_test(module)) {
                    flat.extend(flatten(inner)?);
                }
            }
            Item::Macro(item) if item.ident.is_some() => {
                let body = item.mac.tokens.to_string();
                if ["Contract for", "Job for", "Topic for"]
                    .iter()
                    .any(|header| body.contains(header))
                {
                    bail!("a macro implements a contract; write the impl out so it can be read");
                }
            }
            _ => flat.push(item),
        }
    }
    Ok(flat)
}

fn self_type(item: &ItemImpl) -> Result<(String, bool)> {
    let Type::Path(path) = &*item.self_ty else {
        bail!("a contract is implemented for something other than a named type");
    };
    let segment = path
        .path
        .segments
        .last()
        .context("a contract is implemented for an empty path")?;
    Ok((
        segment.ident.to_string(),
        !matches!(segment.arguments, PathArguments::None),
    ))
}

fn assoc<'a>(item: &'a ItemImpl, name: &str, at: &str) -> Result<&'a Type> {
    item.items
        .iter()
        .find_map(|entry| match entry {
            ImplItem::Type(ty) if ty.ident == name => Some(&ty.ty),
            _ => None,
        })
        .with_context(|| format!("{at}: no `type {name}`"))
}

fn constant<'a>(item: &'a ItemImpl, name: &str) -> Option<&'a Expr> {
    item.items.iter().find_map(|entry| match entry {
        ImplItem::Const(constant) if constant.ident == name => Some(&constant.expr),
        _ => None,
    })
}

fn literal(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

fn seconds(timeout: &Expr) -> Option<u64> {
    let Expr::Call(call) = timeout else {
        return None;
    };
    let Expr::Path(function) = &*call.func else {
        return None;
    };
    let path: Vec<_> = function.path.segments.iter().map(|s| &s.ident).collect();
    if path.len() != 2 || path[0] != "Duration" || path[1] != "from_secs" || call.args.len() != 1 {
        return None;
    }
    product(&call.args[0])
}

fn product(expr: &Expr) -> Option<u64> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Int(number),
            ..
        }) => number.base10_parse().ok(),
        Expr::Binary(binary) if matches!(binary.op, BinOp::Mul(_)) => {
            product(&binary.left)?.checked_mul(product(&binary.right)?)
        }
        _ => None,
    }
}
