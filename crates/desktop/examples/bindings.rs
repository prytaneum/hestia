use std::any::TypeId;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

use api::frontend::RouteVisitor;
use api::protocol::{Envelope, Route};
use hestia_lib::bindings;
use serde::Serialize;
use ts_rs::{Config, TS, TypeVisitor};

const OUT_DIR: &str = "../../apps/web/src/api/generated";

struct Types {
    config: Config,
    seen: HashSet<TypeId>,
    declarations: BTreeMap<String, String>,
}

impl Types {
    fn new() -> Self {
        Self {
            config: Config::new().with_large_int("number"),
            seen: HashSet::new(),
            declarations: BTreeMap::new(),
        }
    }

    fn render(&self) -> String {
        self.declarations
            .values()
            .map(|declaration| format!("export {declaration}\n"))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl TypeVisitor for Types {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        if T::output_path().is_some() {
            let name = T::ident(&self.config);
            let declaration = T::decl(&self.config);
            if let Some(other) = self.declarations.get(&name) {
                assert_eq!(
                    other, &declaration,
                    "two types are called {name}, rename one with #[ts(rename = \"...\")]"
                );
            }
            self.declarations.insert(name, declaration);
        }
        T::visit_dependencies(self);
        T::visit_generics(self);
    }
}

struct Routes {
    types: Types,
    table: String,
}

impl RouteVisitor for Routes {
    fn visit<R>(&mut self)
    where
        R: Route + TS + Send + Sync + 'static,
        R::Body: TS + Send + Sync + 'static,
        <R::Response as Envelope>::Payload: Serialize + TS + 'static,
    {
        R::visit_dependencies(&mut self.types);
        self.types.visit::<R::Body>();
        self.types.visit::<<R::Response as Envelope>::Payload>();
        let config = &self.types.config;
        writeln!(
            self.table,
            "  '{} {}': {{ params: {}; body: {}; response: {} }};",
            R::METHOD,
            R::PATH,
            R::inline(config),
            R::Body::name(config),
            <R::Response as Envelope>::Payload::name(config),
        )
        .expect("writing to a string never fails");
    }
}

fn main() -> std::io::Result<()> {
    let mut routes = Routes {
        types: Types::new(),
        table: String::new(),
    };
    api::frontend::routes(&mut routes);
    bindings::daemon(&mut routes.types);
    write(
        "daemon.ts",
        &format!(
            "export interface Routes {{\n{}}}\n\n{}",
            routes.table,
            routes.types.render()
        ),
    )?;

    let mut desktop = Types::new();
    bindings::desktop(&mut desktop);
    write("desktop.ts", &desktop.render())
}

fn write(name: &str, contents: &str) -> std::io::Result<()> {
    let dir: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(OUT_DIR);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(name), contents)
}
