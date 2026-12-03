use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use kernel::probe::WitEchoed;
use kernel::wire::{Case, Def, Field, Function, Table, Topic, Type};
use serde_json::{json, Value};
use wit_parser::{
    FunctionKind, InterfaceId, Resolve, Type as WitType, TypeDefKind, TypeId, TypeOwner, WorldItem,
};

#[path = "fixture/packages.rs"]
mod packages;

use packages::{crates, packages};

mod shapes {
    wasmtime::component::bindgen!({
        path: ["../sdk/wit/kernel", "tests/wire/shapes"],
        world: "test:shapes/host",
        additional_derives: [serde::Serialize, serde::Deserialize],
    });
}

fn wire_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wire")
}

const FIELD_KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// The names wasmtime renames in the Rust it generates for a record field, a variant or enum case
/// (`Self`) and a type (`Host`, the trait of its interface).
const CASE_KEYWORDS: &[&str] = &["self"];
const TYPE_KEYWORDS: &[&str] = &["host"];

fn refused_name(name: &str, reserved: &[&str]) -> Option<&'static str> {
    let segments_ok = name.split('-').all(|segment| {
        let mut chars = segment.chars();
        chars.next().is_some_and(|c| c.is_ascii_lowercase())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    });
    if !segments_ok {
        return Some("a name is lowercase words that start with a letter");
    }
    if reserved.contains(&name) {
        return Some("wasmtime renames it in the bindings");
    }
    None
}

fn named(context: &str, name: &str, reserved: &[&str]) -> String {
    if let Some(reason) = refused_name(name, reserved) {
        panic!("{context}: `{name}` cannot cross the wire: {reason}");
    }
    name.to_owned()
}

struct Arm {
    interface: String,
    function: String,
    params: usize,
    fallible: bool,
}

const LONG_WAIT_SECS: u64 = 60 * 60;

struct Generator<'a> {
    resolve: &'a Resolve,
    table: Table,
    arms: Vec<Arm>,
    waits: BTreeMap<String, u64>,
}

impl<'a> Generator<'a> {
    fn new(resolve: &'a Resolve, waits: BTreeMap<String, u64>) -> Self {
        Generator {
            resolve,
            table: Table::default(),
            arms: Vec::new(),
            waits,
        }
    }

    fn package(&mut self, name: &str) {
        let resolve = self.resolve;
        let kernel = kernel::table();
        let (_, package) = resolve
            .packages
            .iter()
            .find(|(_, p)| format!("{}:{}", p.name.namespace, p.name.name) == name)
            .unwrap_or_else(|| panic!("no WIT package {name}"));
        let mut imported = BTreeSet::new();
        let mut exported = BTreeSet::new();
        for world in package.worlds.values() {
            let world = &resolve.worlds[*world];
            for (set, items) in [
                (&mut imported, &world.imports),
                (&mut exported, &world.exports),
            ] {
                for item in items.values() {
                    if let WorldItem::Interface { id, .. } = item {
                        set.insert(*id);
                    }
                }
            }
        }
        for id in package.interfaces.values().copied() {
            let interface = &resolve.interfaces[id];
            let name = self.interface_name(id);
            if imported.contains(&id) && !kernel.is_wasm_only(&name) {
                for function in interface.functions.values() {
                    self.function(&name, function);
                }
            }
            let topic = match kernel.export_of(&name) {
                Some(export) => export == kernel::Export::Topic,
                None => name
                    .rsplit('/')
                    .next()
                    .is_some_and(|n| n.starts_with("on-")),
            };
            if exported.contains(&id) && topic {
                self.topic(&name, interface);
            }
        }
    }

    fn interface_name(&self, id: InterfaceId) -> String {
        let interface = &self.resolve.interfaces[id];
        let package = &self.resolve.packages[interface.package.expect("a package interface")];
        format!(
            "{}:{}/{}",
            package.name.namespace,
            package.name.name,
            interface.name.as_deref().expect("a named interface")
        )
    }

    fn function(&mut self, interface: &str, function: &wit_parser::Function) {
        assert!(
            matches!(function.kind, FunctionKind::Freestanding),
            "{interface}.{}: only plain functions cross the wire",
            function.name
        );
        let params = function
            .params
            .iter()
            .map(|param| Field {
                name: param.name.clone(),
                ty: self.ty(&param.ty),
            })
            .collect();
        let (result, fallible) = self.outcome(interface, function);
        self.arms.push(Arm {
            interface: interface.to_owned(),
            function: function.name.clone(),
            params: function.params.len(),
            fallible,
        });
        let long = function
            .docs
            .contents
            .as_deref()
            .is_some_and(|docs| docs.lines().any(|line| line.trim() == "@long"));
        let timeout = match long {
            true => LONG_WAIT_SECS,
            false => self
                .waits
                .get(&format!("{interface}.{}", function.name))
                .copied()
                .unwrap_or(proto::contract::DEFAULT_TIMEOUT.as_secs()),
        };
        self.table.functions.push(Function {
            interface: interface.to_owned(),
            name: function.name.clone(),
            params,
            result,
            long,
            timeout,
        });
    }

    fn outcome(
        &mut self,
        interface: &str,
        function: &wit_parser::Function,
    ) -> (Option<Type>, bool) {
        let Some(returned) = function.result else {
            return (None, false);
        };
        let failing = match self.follow(returned) {
            WitType::Id(id) => match &self.resolve.types[id].kind {
                TypeDefKind::Result(result) => Some(result.clone()),
                _ => None,
            },
            _ => None,
        };
        let Some(result) = failing else {
            return (Some(self.ty(&returned)), false);
        };
        let plugin_error = result.err.map(|err| self.follow(err)).is_some_and(|err| {
            matches!(err, WitType::Id(_)) && self.key(err) == "hestia:kernel/types.plugin-error"
        });
        assert!(
            plugin_error,
            "{interface}.{} must fail with plugin-error",
            function.name
        );
        (result.ok.map(|ok| self.ty(&ok)), true)
    }

    fn topic(&mut self, interface: &str, found: &wit_parser::Interface) {
        let handle = found.functions.get("handle");
        let [param] = handle.map(|f| f.params.as_slice()).unwrap_or_default() else {
            panic!("{interface}: a topic has one function, `handle`, taking the event");
        };
        assert_eq!(found.functions.len(), 1, "{interface}");
        let event = self.ty(&param.ty);
        self.table.topics.push(Topic {
            interface: interface.to_owned(),
            event,
        });
    }

    fn follow(&self, ty: WitType) -> WitType {
        match ty {
            WitType::Id(id) => match self.resolve.types[id].kind {
                TypeDefKind::Type(inner) => self.follow(inner),
                _ => ty,
            },
            _ => ty,
        }
    }

    fn key(&self, ty: WitType) -> String {
        let WitType::Id(id) = ty else {
            panic!("a primitive has no name")
        };
        let def = &self.resolve.types[id];
        let TypeOwner::Interface(owner) = def.owner else {
            panic!("a named type belongs to an interface")
        };
        let interface = self.interface_name(owner);
        let name = named(
            &interface,
            def.name.as_deref().expect("a named type"),
            TYPE_KEYWORDS,
        );
        format!("{interface}.{name}")
    }

    fn ty(&mut self, ty: &WitType) -> Type {
        let id = match self.follow(*ty) {
            WitType::Bool => return Type::Bool,
            WitType::U8 => return Type::U8,
            WitType::U16 => return Type::U16,
            WitType::U32 => return Type::U32,
            WitType::U64 => return Type::U64,
            WitType::S8 => return Type::S8,
            WitType::S16 => return Type::S16,
            WitType::S32 => return Type::S32,
            WitType::S64 => return Type::S64,
            WitType::F32 => return Type::F32,
            WitType::F64 => return Type::F64,
            WitType::Char => return Type::Char,
            WitType::String => return Type::String,
            WitType::ErrorContext => panic!("error-context does not cross the wire"),
            WitType::Id(id) => id,
        };
        self.defined(id)
    }

    fn defined(&mut self, id: TypeId) -> Type {
        let resolve = self.resolve;
        let def = &resolve.types[id];
        match &def.kind {
            TypeDefKind::Record(record) => {
                let key = self.key(WitType::Id(id));
                let fields = record
                    .fields
                    .iter()
                    .map(|f| Field {
                        name: named(&key, &f.name, FIELD_KEYWORDS),
                        ty: self.ty(&f.ty),
                    })
                    .collect();
                self.table.types.insert(key.clone(), Def::Record(fields));
                Type::Named(key)
            }
            TypeDefKind::Variant(variant) => {
                let key = self.key(WitType::Id(id));
                let cases = variant
                    .cases
                    .iter()
                    .map(|c| Case {
                        name: named(&key, &c.name, CASE_KEYWORDS),
                        ty: c.ty.as_ref().map(|ty| self.ty(ty)),
                    })
                    .collect();
                self.table.types.insert(key.clone(), Def::Variant(cases));
                Type::Named(key)
            }
            TypeDefKind::Enum(found) => {
                let key = self.key(WitType::Id(id));
                let names = found
                    .cases
                    .iter()
                    .map(|c| named(&key, &c.name, CASE_KEYWORDS))
                    .collect();
                self.table.types.insert(key.clone(), Def::Enum(names));
                Type::Named(key)
            }
            TypeDefKind::Tuple(tuple) => {
                Type::Tuple(tuple.types.iter().map(|t| self.ty(t)).collect())
            }
            TypeDefKind::List(item) => Type::List(Box::new(self.ty(item))),
            TypeDefKind::Option(inner) => {
                let inner = self.ty(inner);
                assert!(
                    !matches!(inner, Type::Option(_)),
                    "option<option<T>> is not distinguishable from option<T> as null"
                );
                Type::Option(Box::new(inner))
            }
            TypeDefKind::Result(result) => Type::Result {
                ok: result.ok.as_ref().map(|t| Box::new(self.ty(t))),
                err: result.err.as_ref().map(|t| Box::new(self.ty(t))),
            },
            other => panic!("{} does not cross the wire", other.as_str()),
        }
    }
}

fn resolve(dirs: &[PathBuf]) -> Resolve {
    let mut resolve = Resolve {
        all_features: true,
        ..Resolve::default()
    };
    for dir in dirs {
        resolve.push_dir(dir).unwrap();
    }
    resolve
}

fn contract_timeouts() -> BTreeMap<String, u64> {
    fn sources(dir: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            match path.is_dir() {
                true => sources(&path, found),
                false if path.extension().is_some_and(|ext| ext == "rs") => {
                    found.push(std::fs::read_to_string(&path).unwrap())
                }
                false => {}
            }
        }
    }
    let mut files = Vec::new();
    sources(&crates().join("proto/src"), &mut files);
    let mut timeouts = BTreeMap::new();
    for source in &files {
        for chunk in source.split("impl Contract for ").skip(1) {
            let name: String = chunk
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let body = chunk.split("\n}").next().unwrap();
            let seconds = match body.split_once("const TIMEOUT: Duration = Duration::from_secs(") {
                Some((_, rest)) => {
                    rest.split_once(')')
                        .unwrap()
                        .0
                        .split('*')
                        .map(|factor| {
                            factor.trim().parse::<u64>().unwrap_or_else(|_| {
                                panic!("{name}: TIMEOUT is `from_secs(<int> * …)`")
                            })
                        })
                        .product()
                }
                None => {
                    assert!(!body.contains("TIMEOUT"), "{name}: unreadable TIMEOUT");
                    proto::contract::DEFAULT_TIMEOUT.as_secs()
                }
            };
            timeouts.insert(name, seconds);
        }
    }
    timeouts
}

// A contract is found by name inside the adapter's block, so one called through a helper outside
// it is not counted.
fn adapter_waits() -> BTreeMap<String, u64> {
    let contracts = contract_timeouts();
    let mut waits = BTreeMap::new();
    for (name, dir) in packages()
        .iter()
        .filter(|(name, _)| *name != "hestia:kernel")
    {
        let source = std::fs::read_to_string(dir.join("../host.rs")).unwrap();
        for block in source.split("self.link").skip(1) {
            let site = block
                .split_once("(\"")
                .unwrap_or_else(|| panic!("{name}: link takes its site as a literal tuple"))
                .1;
            let mut quoted = site.split('"');
            let (interface, function) = (quoted.next().unwrap(), quoted.nth(1).unwrap());
            let called: BTreeSet<&str> = block
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|token| contracts.contains_key(*token))
                .collect();
            if !called.is_empty() {
                let seconds = called.iter().map(|contract| contracts[*contract]).sum();
                waits.insert(format!("{interface}.{function}"), seconds);
            }
        }
    }
    waits
}

fn generate(skip: &[&str]) -> (Table, Vec<Arm>) {
    let packages = packages();
    let dirs: Vec<_> = packages.iter().map(|(_, dir)| dir.clone()).collect();
    let resolve = resolve(&dirs);
    let mut generator = Generator::new(&resolve, adapter_waits());
    for (name, _) in packages.iter().filter(|(name, _)| !skip.contains(name)) {
        generator.package(name);
    }
    let kernel = kernel::table();
    let Generator {
        mut table, arms, ..
    } = generator;
    let listed: BTreeSet<&str> = table
        .functions
        .iter()
        .map(|function| function.interface.as_str())
        .chain(table.topics.iter().map(|topic| topic.interface.as_str()))
        .filter_map(|interface| interface.split_once('/').map(|(package, _)| package))
        .collect();
    let versions = listed
        .into_iter()
        .map(|package| {
            let version = kernel
                .version(package)
                .unwrap_or_else(|| panic!("{package} states no version"));
            (package.to_owned(), version.to_owned())
        })
        .collect();
    table.versions = versions;
    (table, arms)
}

fn real() -> Table {
    generate(&[]).0
}

fn production() -> (Table, Vec<Arm>) {
    generate(&["hestia:probe"])
}

fn bindings_path(arm: &Arm) -> &'static str {
    let package = arm
        .interface
        .split_once('/')
        .map_or("", |(package, _)| package);
    match package {
        "hestia:kernel" => "crate::runtime::bindings::hestia::kernel",
        "hestia:game" => "super::game::bindings::hestia::game",
        "hestia:instances" => "super::instances::bindings::hestia::instances",
        "hestia:servers" => "super::servers::bindings::hestia::servers",
        "hestia:content" => "super::content::bindings::hestia::content",
        _ => panic!(
            "{}.{} has no dispatch: give package {package} its bindings path",
            arm.interface, arm.function
        ),
    }
}

fn dispatch_source(arms: &[Arm]) -> String {
    let rust = |name: &str| {
        let name = name.replace('-', "_");
        match FIELD_KEYWORDS.contains(&name.as_str()) {
            true => format!("{name}_"),
            false => name,
        }
    };
    let key = |arm: &Arm| format!("(\"{}\", \"{}\")", arm.interface, arm.function);
    let calls: Vec<String> = arms
        .iter()
        .map(|arm| {
            let interface = rust(arm.interface.rsplit('/').next().unwrap());
            let args: String = (0..arm.params).map(|_| ", arg(&mut args)?").collect();
            let call = format!(
                "{}::{interface}::Host::{}(state{args}).await",
                bindings_path(arm),
                rust(&arm.function)
            );
            let wrapped = match arm.fallible {
                true => format!("answer({call})"),
                false => format!("plain({call})"),
            };
            format!("{} => {wrapped},", key(arm))
        })
        .collect();
    format!(
        "// Generated by crates/kernel/tests/wire.rs: run scripts/gen-wire.sh. Do not edit.\n\
         use serde_json::Value;\n\n\
         use super::call::{{answer, arg, plain}};\n\
         use crate::runtime::{{GuestError, State}};\n\n\
         pub(crate) async fn dispatch(\n\
         state: &mut State,\n\
         interface: &str,\n\
         function: &str,\n\
         args: Vec<Value>,\n\
         ) -> Result<Value, GuestError> {{\n\
         let mut args = args.into_iter();\n\
         match (interface, function) {{\n{}\n_ => Err(GuestError::Unsupported),\n}}\n}}\n",
        calls.join("\n")
    )
}

fn rustfmt(source: &str) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("rustfmt")
        .args(["--edition", "2021", "--emit", "stdout"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("rustfmt formats the generated dispatch");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "rustfmt refused the dispatch");
    String::from_utf8(output.stdout).unwrap()
}

fn generated_file(path: &Path, generated: &str, what: &str) {
    if std::env::var_os("HESTIA_GEN_WIRE").is_some() {
        std::fs::write(path, generated).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        generated,
        "{what} is stale: run scripts/gen-wire.sh"
    );
}

#[test]
fn the_ui_table_and_its_dispatch_are_the_wit_they_were_generated_from() {
    let (table, arms) = production();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    generated_file(
        &src.join("wire/ui.json"),
        &(serde_json::to_string_pretty(&table).unwrap() + "\n"),
        "ui.json",
    );
    generated_file(
        &src.join("api/dispatch.rs"),
        &rustfmt(&dispatch_source(&arms)),
        "dispatch.rs",
    );
}

#[test]
fn a_function_waits_as_long_as_the_contracts_it_calls_and_a_long_one_for_its_job() {
    let table = kernel::wire::ui();
    let wait = |interface: &str, function: &str| {
        table
            .function(interface, function)
            .unwrap_or_else(|| panic!("{interface}.{function}"))
            .timeout
    };
    assert_eq!(wait("hestia:servers/server-read", "list"), 10);
    assert_eq!(wait("hestia:servers/server-files", "move"), 600);
    assert_eq!(wait("hestia:kernel/app", "info"), 10);
    assert_eq!(
        wait("hestia:servers/server-manage", "create"),
        LONG_WAIT_SECS
    );
    let call = <proto::plugin::PluginUiCall as proto::Contract>::TIMEOUT.as_secs();
    assert!(
        table
            .functions
            .iter()
            .all(|function| function.timeout <= call),
        "plugin.ui.call must wait as long as the longest function"
    );
}

fn fixture() -> Table {
    let resolve = resolve(&[crates().join("sdk/wit/kernel"), wire_dir().join("shapes")]);
    let mut generator = Generator::new(&resolve, BTreeMap::new());
    generator.package("test:shapes");
    generator.table
}

#[test]
fn the_fixture_table_is_the_wit_it_was_generated_from() {
    let path = wire_dir().join("shapes.json");
    let generated = serde_json::to_string_pretty(&fixture()).unwrap() + "\n";
    if std::env::var_os("HESTIA_GEN_WIRE").is_some() {
        std::fs::write(&path, &generated).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        generated,
        "shapes.json is stale: run scripts/gen-wire.sh"
    );
}

fn waiting_adapters() -> BTreeSet<String> {
    let mut waiting = BTreeSet::new();
    for (name, dir) in packages()
        .iter()
        .filter(|(name, _)| *name != "hestia:kernel")
    {
        let source = std::fs::read_to_string(dir.join("../host.rs")).unwrap();
        for call in source.split("link_long(").skip(1) {
            let call = call.split(';').next().unwrap();
            let site = call
                .split_once("(\"")
                .unwrap_or_else(|| panic!("{name}: link_long takes its site as a literal tuple"))
                .1;
            let mut quoted = site.split('"');
            let (interface, function) = (quoted.next().unwrap(), quoted.nth(1).unwrap());
            waiting.insert(format!("{interface}.{function}"));
        }
    }
    waiting
}

#[test]
fn a_function_is_long_exactly_when_its_adapter_waits_on_a_job() {
    let tagged: BTreeSet<String> = real()
        .functions
        .iter()
        .filter(|function| function.long)
        .map(|function| format!("{}.{}", function.interface, function.name))
        .collect();
    let waiting = waiting_adapters();
    assert!(
        !waiting.is_empty(),
        "the scan found no adapter that waits on a job"
    );
    assert_eq!(
        waiting.difference(&tagged).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "these adapters wait on a job: tag the function `/// @long` in its WIT"
    );
    assert_eq!(
        tagged.difference(&waiting).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "these functions are tagged `@long` but their adapter never waits on a job"
    );
}

#[test]
fn only_topics_are_subscribable_and_hooks_and_providers_stay_wasm() {
    let table = real();
    assert!(!table.topics.is_empty());
    for topic in &table.topics {
        let name = topic.interface.rsplit('/').next().unwrap();
        assert!(
            name.starts_with("on-"),
            "{}: a topic is `on-*`",
            topic.interface
        );
    }
    for function in &table.functions {
        let name = function.interface.rsplit('/').next().unwrap();
        assert!(
            !name.starts_with("before-") && !name.starts_with("on-") && !name.contains("provider"),
            "{}: a hook, topic or provider is not a call",
            function.interface
        );
    }
}

fn echo(table: &Table) -> &Function {
    table.function("test:shapes/calls", "echo").unwrap()
}

fn vectors() -> Value {
    serde_json::from_str(&std::fs::read_to_string(wire_dir().join("vectors.json")).unwrap())
        .unwrap()
}

#[test]
fn every_type_family_round_trips_through_the_generated_bindings() {
    let table = fixture();
    let function = echo(&table);
    for sample in vectors()["valid"].as_array().unwrap() {
        let wire_args = json!([sample, null]);
        let mut args = table
            .args_from_wire(function, &wire_args)
            .unwrap()
            .into_iter();
        let value: shapes::test::shapes::types::Sample =
            serde_json::from_value(args.next().unwrap()).unwrap();
        let again: Option<shapes::test::shapes::types::Sample> =
            serde_json::from_value(args.next().unwrap()).unwrap();
        assert!(again.is_none());
        let answer = table
            .result_to_wire(function, &serde_json::to_value(&value).unwrap())
            .unwrap();
        assert_eq!(&answer, sample);
    }
}

#[test]
fn a_value_that_does_not_fit_its_type_is_refused() {
    let table = fixture();
    let function = echo(&table);
    let valid = vectors()["valid"][0].clone();
    for case in vectors()["invalid"].as_array().unwrap() {
        let pointer = case["pointer"].as_str().unwrap();
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        let mut sample = valid.clone();
        let object = sample.pointer_mut(parent).unwrap().as_object_mut().unwrap();
        if case["remove"].as_bool().unwrap_or(false) {
            object.remove(key);
        } else {
            object.insert(key.to_owned(), case["value"].clone());
        }
        let error = table
            .args_from_wire(function, &json!([sample, null]))
            .expect_err(&format!("{pointer}: {}", case["why"]))
            .to_string();
        let at = case["at"].as_str().unwrap_or(&pointer[1..]);
        let expected = std::iter::once("value").chain(Some(at).filter(|at| !at.is_empty()));
        let expected = expected.collect::<Vec<_>>().join(".");
        let path = error.split(':').next().unwrap();
        assert!(
            path == expected || path.starts_with(&format!("{expected}.")),
            "{pointer}: the error is at `{path}`, not under `{expected}`: {}",
            case["why"]
        );
    }
}

#[test]
fn a_name_the_bindings_would_rename_or_merge_is_refused() {
    for name in ["a-BC", "A", "a-1b", "1a", "a--b", "", "a_b"] {
        assert!(refused_name(name, &[]).is_some(), "{name}");
    }
    assert!(refused_name("type", FIELD_KEYWORDS).is_some());
    assert!(refused_name("self", CASE_KEYWORDS).is_some());
    assert!(refused_name("host", TYPE_KEYWORDS).is_some());
    for name in ["a", "maybe-wide", "x2", "a1-b2", "dark-blue", "host"] {
        assert!(refused_name(name, FIELD_KEYWORDS).is_none(), "{name}");
    }
}

#[test]
fn the_production_bindings_have_the_serde_shape_the_codec_converts() {
    let table = real();
    let echo = table.function("hestia:probe/read", "echo").unwrap();
    let ty = echo.result.as_ref().unwrap();
    let wire = json!({ "text": "hi", "length": 2 });
    let value: WitEchoed = serde_json::from_value(table.from_wire(ty, &wire).unwrap()).unwrap();
    assert_eq!((value.text.as_str(), value.length), ("hi", 2));
    let again = table.to_wire(ty, &serde_json::to_value(&value).unwrap());
    assert_eq!(again.unwrap(), wire);
}

#[test]
fn a_call_carries_one_argument_per_parameter_and_scalars_cross_alone() {
    let table = fixture();
    let function = echo(&table);
    assert!(table.args_from_wire(function, &json!([])).is_err());
    assert!(table.args_from_wire(function, &json!(null)).is_err());
    let size = table.function("test:shapes/calls", "size").unwrap();
    let args = table.args_from_wire(size, &json!(["AAEC/w=="])).unwrap();
    assert_eq!(args, vec![json!([0, 1, 2, 255])]);
    assert_eq!(table.result_to_wire(size, &json!(4)).unwrap(), json!("4"));
    let build = table.function("test:shapes/calls", "build").unwrap();
    assert!(build.long && build.result.is_none());
    assert_eq!(
        table.result_to_wire(build, &Value::Null).unwrap(),
        Value::Null
    );
}

#[test]
fn the_error_names_where_and_never_the_value() {
    let table = fixture();
    let mut sample = vectors()["valid"][0].clone();
    sample["wide"] = json!("hunter2-not-a-number");
    let error = table
        .args_from_wire(echo(&table), &json!([sample, null]))
        .unwrap_err()
        .to_string();
    assert!(error.starts_with("value.wide:"), "{error}");
    assert!(!error.contains("hunter2"), "{error}");
}
