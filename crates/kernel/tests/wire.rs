use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use kernel::wire::{Case, Def, Field, Function, Table, Topic, Type};
use serde_json::{json, Value};
use wit_parser::{
    FunctionKind, InterfaceId, Resolve, Type as WitType, TypeDefKind, TypeId, TypeOwner, WorldItem,
};

#[allow(dead_code)]
mod shapes {
    wasmtime::component::bindgen!({
        path: ["../sdk/wit/kernel", "tests/wire/shapes"],
        world: "test:shapes/host",
        additional_derives: [serde::Serialize, serde::Deserialize],
    });
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn wire_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/wire")
}

/// Reads the WIT into the table both ends of the bridge interpret. A type the wire cannot carry
/// panics here, so a package that grows one fails its generation, not a call.
struct Generator<'a> {
    resolve: &'a Resolve,
    table: Table,
}

impl<'a> Generator<'a> {
    fn new(resolve: &'a Resolve) -> Self {
        Generator {
            resolve,
            table: Table::default(),
        }
    }

    fn package(&mut self, name: &str) {
        let resolve = self.resolve;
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
            if imported.contains(&id) {
                for function in interface.functions.values() {
                    self.function(&name, function);
                }
            }
            if exported.contains(&id)
                && name
                    .rsplit('/')
                    .next()
                    .is_some_and(|n| n.starts_with("on-"))
            {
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
        let result = self.outcome(interface, function);
        let long = function
            .docs
            .contents
            .as_deref()
            .is_some_and(|docs| docs.lines().any(|line| line.trim() == "@long"));
        self.table.functions.push(Function {
            interface: interface.to_owned(),
            name: function.name.clone(),
            params,
            result,
            long,
        });
    }

    fn outcome(&mut self, interface: &str, function: &wit_parser::Function) -> Option<Type> {
        let failure = format!(
            "{interface}.{} must return result<_, plugin-error>",
            function.name
        );
        let Some(WitType::Id(id)) = function.result.map(|ty| self.follow(ty)) else {
            panic!("{failure}");
        };
        let TypeDefKind::Result(result) = &self.resolve.types[id].kind else {
            panic!("{failure}");
        };
        let plugin_error = result.err.map(|err| self.follow(err)).is_some_and(|err| {
            matches!(err, WitType::Id(_)) && self.key(err) == "hestia:kernel/types.plugin-error"
        });
        assert!(plugin_error, "{failure}");
        result.ok.map(|ok| self.ty(&ok))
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
        format!(
            "{}.{}",
            self.interface_name(owner),
            def.name.as_deref().expect("a named type")
        )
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
                        name: f.name.clone(),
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
                        name: c.name.clone(),
                        ty: c.ty.as_ref().map(|ty| self.ty(ty)),
                    })
                    .collect();
                self.table.types.insert(key.clone(), Def::Variant(cases));
                Type::Named(key)
            }
            TypeDefKind::Enum(found) => {
                let key = self.key(WitType::Id(id));
                let names = found.cases.iter().map(|c| c.name.clone()).collect();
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

const PACKAGES: [(&str, &str); 4] = [
    ("hestia:game", "kernel/src/api/game/wit"),
    ("hestia:instances", "kernel/src/api/instances/wit"),
    ("hestia:servers", "kernel/src/api/servers/wit"),
    ("hestia:content", "kernel/src/api/content/wit"),
];

fn real() -> Table {
    let mut dirs = vec![crates().join("sdk/wit/kernel")];
    dirs.extend(PACKAGES.iter().map(|(_, dir)| crates().join(dir)));
    dirs.push(crates().join("kernel/src/api/probe/wit"));
    let resolve = resolve(&dirs);
    let mut generator = Generator::new(&resolve);
    for (name, _) in PACKAGES {
        generator.package(name);
    }
    generator.package("hestia:probe");
    generator.table
}

fn fixture() -> Table {
    let resolve = resolve(&[crates().join("sdk/wit/kernel"), wire_dir().join("shapes")]);
    let mut generator = Generator::new(&resolve);
    generator.package("test:shapes");
    generator.table
}

/// `HESTIA_GEN_WIRE=1 cargo test the_fixture_table` rewrites the checked-in table; otherwise a stale one fails.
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

/// Every adapter function of a built-in package that waits on a job, as `<interface>.<function>`.
fn waiting_adapters() -> BTreeSet<String> {
    let mut waiting = BTreeSet::new();
    for package in ["content", "game", "instances", "probe", "servers"] {
        let path = crates().join(format!("kernel/src/api/{package}/host.rs"));
        let source = std::fs::read_to_string(path).unwrap();
        let (mut interface, mut function) = (None::<String>, None::<String>);
        for line in source.lines() {
            if let Some(module) = line
                .strip_prefix("impl ")
                .and_then(|rest| rest.strip_suffix("::Host for State {"))
            {
                interface = Some(module.replace('_', "-"));
            } else if let Some(rest) = line.strip_prefix("    async fn ") {
                function = rest.split('(').next().map(|name| name.replace('_', "-"));
            } else if line.starts_with('}') {
                (interface, function) = (None, None);
            } else if line.contains("run_job") || line.contains("job_by_side!(") {
                if let (Some(interface), Some(function)) = (&interface, &function) {
                    waiting.insert(format!("hestia:{package}/{interface}.{function}"));
                }
            }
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
    let topics: BTreeSet<&str> = table.topics.iter().map(|t| t.interface.as_str()).collect();
    assert_eq!(
        topics,
        BTreeSet::from([
            "hestia:content/on-content-changed",
            "hestia:instances/on-instance-changed",
            "hestia:instances/on-instance-exited",
            "hestia:instances/on-instance-launched",
            "hestia:servers/on-server-changed",
            "hestia:servers/on-server-ready",
            "hestia:servers/on-server-started",
            "hestia:servers/on-server-stopped",
        ])
    );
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

/// The dispatch a generated arm performs: decode the arguments off the wire into the bindings'
/// own types, hand them to the host function, encode what it answers.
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
        assert!(
            table
                .args_from_wire(function, &json!([sample, null]))
                .is_err(),
            "{pointer}: {}",
            case["why"]
        );
    }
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
