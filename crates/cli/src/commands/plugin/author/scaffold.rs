use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use clap::Args;
use kernel::Shape;

use super::lock::{quote, Lock};
use super::project::{LOCK, MANIFEST};
use super::ui::SOURCE;
use crate::ui::{self, View};

const REPOSITORY: &str = "https://github.com/prytaneum/hestia";

#[derive(Args)]
pub struct NewArgs {
    /// The plugin's id: lowercase letters, digits and '-'; also its directory
    id: String,
    /// Depend on the SDK in this checkout of Hestia instead of a release; a UI module needs it
    #[arg(long, value_name = "DIR")]
    sdk: Option<PathBuf>,
    /// The Hestia release the SDK and the CI's `hestia` come from
    #[arg(long, value_name = "TAG")]
    tag: Option<String>,
    /// Add a UI module: a Bun, Vite, React and TypeScript project in ui-src/
    #[arg(long)]
    ui: bool,
    /// A UI module and no WASM component
    #[arg(long, conflicts_with = "ui")]
    ui_only: bool,
}

impl NewArgs {
    fn module(&self) -> bool {
        self.ui || self.ui_only
    }

    fn component(&self) -> bool {
        !self.ui_only
    }
}

// Windows' canonical form starts with `\\?\`, which belongs in no manifest.
fn plain(dir: &Path) -> String {
    let text = dir.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC") => rest.to_owned(),
        _ => text.into_owned(),
    }
}

fn sdk_dependency(args: &NewArgs, tag: &str) -> Result<String> {
    let features = r#"features = ["lifecycle"]"#;
    Ok(match &args.sdk {
        Some(dir) => {
            let dir = std::fs::canonicalize(dir)
                .with_context(|| format!("cannot read {}", dir.display()))?;
            let dir = dir.join("crates/sdk");
            if !dir.join("Cargo.toml").is_file() {
                bail!("{} holds no crates/sdk", dir.display());
            }
            format!(
                "hestia-sdk = {{ path = {}, {features} }}",
                quote(&plain(&dir))
            )
        }
        None => format!(
            "hestia-sdk = {{ git = {}, tag = {}, {features} }}",
            quote(REPOSITORY),
            quote(tag)
        ),
    })
}

fn ui_dependency(args: &NewArgs) -> Result<String> {
    let Some(dir) = &args.sdk else {
        bail!("`@hestia/ui` is not distributed yet; build a UI module with `--sdk <checkout of Hestia>`");
    };
    let dir =
        std::fs::canonicalize(dir).with_context(|| format!("cannot read {}", dir.display()))?;
    let dir = dir.join("packages/ui");
    if !dir.join("package.json").is_file() {
        bail!("{} holds no packages/ui", dir.display());
    }
    Ok(format!("file:{}", plain(&dir)))
}

fn json(value: serde_json::Value) -> String {
    format!("{value:#}\n")
}

fn ui_files(args: &NewArgs) -> Result<Vec<(String, String)>> {
    let id = &args.id;
    let file = |name: &str| format!("{SOURCE}/{name}");
    Ok(vec![
        (
            file("package.json"),
            json(serde_json::json!({
                "name": format!("{id}-ui"),
                "private": true,
                "type": "module",
                "scripts": {
                    "build": "bun run --bun vite build",
                    "typecheck": "tsc --noEmit"
                },
                "dependencies": {
                    "@hestia/ui": ui_dependency(args)?,
                    "react": "19.3.1",
                    "react-dom": "19.3.1"
                },
                "devDependencies": {
                    "@types/react": "19.3.3",
                    "@types/react-dom": "19.3.0",
                    "typescript": "7.0.2",
                    "vite": "8.3.6"
                }
            })),
        ),
        (
            file("vite.config.ts"),
            "import { hestia } from '@hestia/ui/vite';\nimport { defineConfig } from 'vite';\n\n\
             export default defineConfig({ plugins: [hestia()] });\n"
                .to_owned(),
        ),
        (
            file("tsconfig.json"),
            json(serde_json::json!({
                "include": ["src"],
                "compilerOptions": {
                    "target": "ES2022",
                    "module": "ESNext",
                    "moduleResolution": "bundler",
                    "lib": ["ES2022", "DOM"],
                    "jsx": "react-jsx",
                    "strict": true,
                    "noEmit": true,
                    "skipLibCheck": true,
                    "verbatimModuleSyntax": true
                }
            })),
        ),
        (
            file("src/index.tsx"),
            format!(
                "import {{ definePlugin, Page, Text }} from '@hestia/ui';\n\n\
                 function Home() {{\n  return (\n    <Page title=\"{id}\">\n      <Text>Hello from {id}</Text>\n    </Page>\n  );\n}}\n\n\
                 export default definePlugin({{ pages: {{ home: Home }} }});\n"
            ),
        ),
    ])
}

fn ci(args: &NewArgs, tag: &str) -> String {
    let mut steps = vec!["- uses: actions/checkout@v4".to_owned()];
    if args.component() {
        steps.push(
            "- uses: dtolnay/rust-toolchain@stable\n        with:\n          targets: wasm32-wasip2"
                .to_owned(),
        );
    }
    if args.module() {
        steps.push("- uses: oven-sh/setup-bun@v2".to_owned());
    }
    steps.push(format!(
        "- run: cargo install --git {REPOSITORY} --tag {tag} --locked cli"
    ));
    if args.component() {
        steps.push("- run: hestia plugin test".to_owned());
    }
    steps.push("- run: hestia plugin check".to_owned());
    let steps: Vec<String> = steps.iter().map(|step| format!("      {step}\n")).collect();
    format!(
        "name: ci\non: [push, pull_request]\n\njobs:\n  plugin:\n    runs-on: ubuntu-latest\n    steps:\n{}",
        steps.concat()
    )
}

pub(super) fn files(args: &NewArgs, tag: &str) -> Result<Vec<(String, String)>> {
    let id = &args.id;
    let api = kernel::table().version("hestia:kernel").unwrap_or_default();
    let mut manifest = format!(
        "id = {}\nname = {}\nversion = \"0.1.0\"\n",
        quote(id),
        quote(id)
    );
    if args.module() {
        manifest.push_str(&format!(
            "\n[[contributes.pages]]\nid = \"home\"\ntitle = {}\nslot = \"nav\"\n",
            quote(id)
        ));
    }
    let parsed = kernel::Manifest::parse(&manifest)?;
    let shape = Shape {
        imports: Vec::new(),
        exports: match args.component() {
            true => vec![format!("hestia:kernel/lifecycle@{api}")],
            false => Vec::new(),
        },
        frame: false,
    };
    let grant = kernel::derive_everywhere(&kernel::table(), &parsed, &shape)?;
    let lock = Lock::of(&parsed, &grant, &shape, Some(api.to_owned())).render();
    let mut ignored = String::new();
    if args.component() {
        ignored.push_str("/target\n/plugin.wasm\n");
    }
    if args.module() {
        ignored.push_str("/ui\nnode_modules\n");
    }
    ignored.push_str("*.hplugin\n");
    let mut files = vec![
        (MANIFEST.to_owned(), manifest),
        (LOCK.to_owned(), lock),
        (".gitignore".to_owned(), ignored),
        (".github/workflows/ci.yml".to_owned(), ci(args, tag)),
    ];
    if args.component() {
        files.extend([
            (
                "Cargo.toml".to_owned(),
                format!(
                    "[package]\nname = {}\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n\
                     [workspace]\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\n{}\n\n[profile.release]\nopt-level = \"s\"\nlto = true\nstrip = true\n",
                    quote(id),
                    sdk_dependency(args, tag)?
                ),
            ),
            (
                "src/lib.rs".to_owned(),
                format!(
                    "use hestia::log::{{write, Level}};\nuse hestia::{{Error, Lifecycle}};\n\n\
                     struct Plugin;\n\nimpl Lifecycle for Plugin {{\n    fn init() -> Result<(), Error> {{\n        \
                     write(Level::Info, \"{id} started\");\n        Ok(())\n    }}\n}}\n\nhestia::export!(Plugin);\n\n\
                     #[cfg(test)]\nmod tests {{\n    use super::*;\n\n    #[test]\n    fn init_logs_through_the_host() {{\n        \
                     Plugin::init().unwrap();\n        assert!(hestia::mock::calls().contains(&\"hestia:kernel/log#write\".to_owned()));\n    }}\n}}\n"
                ),
            ),
            (
                "rust-toolchain.toml".to_owned(),
                "[toolchain]\nchannel = \"stable\"\ntargets = [\"wasm32-wasip2\"]\n".to_owned(),
            ),
        ]);
    }
    if args.module() {
        files.extend(ui_files(args)?);
    }
    Ok(files)
}

pub fn run(args: NewArgs) -> Result<()> {
    let tag = args
        .tag
        .clone()
        .unwrap_or_else(|| format!("v{}", common::app::VERSION));
    let files = files(&args, &tag)?;
    let manifest = files
        .iter()
        .find_map(|(name, text)| (name == MANIFEST).then_some(text))
        .context("no manifest")?;
    kernel::Manifest::parse(manifest)?;
    let dir = Path::new(&args.id);
    if dir.exists() {
        bail!("{} already exists", dir.display());
    }
    for (name, text) in &files {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?;
    }
    ui::show(View::line(format!(
        "created {}; build it with `hestia plugin check`",
        dir.display()
    )))
}
