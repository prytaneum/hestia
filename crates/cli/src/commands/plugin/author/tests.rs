use std::path::Path;

use kernel::{Bundle, Hplugin, Icon, Index, Manifest, Shape, Stability, Table};
use sha2::{Digest, Sha256};

use super::entry;
use super::inspect::review;
use super::lock::{quote, Lock};
use super::pack::package;
use super::project::{Source, LOCK};
use super::publish::{publish, PublishArgs};

const NOW: u64 = 1_800_000_000;

fn leb(length: usize) -> u8 {
    u8::try_from(length).expect("a short name")
}

fn component(imports: &[&str], exports: &[&str]) -> Vec<u8> {
    let name = |name: &str| [&[0, leb(name.len())][..], name.as_bytes()].concat();
    let section = |id: u8, body: Vec<u8>| [&[id, leb(body.len())][..], &body].concat();
    let mut wasm = vec![0, 0x61, 0x73, 0x6d, 0x0d, 0, 1, 0];
    wasm.extend(section(7, vec![1, 0x42, 0]));
    let imported: Vec<u8> = imports
        .iter()
        .flat_map(|import| [name(import), vec![0x05, 0]].concat())
        .collect();
    wasm.extend(section(10, [&[leb(imports.len())][..], &imported].concat()));
    let exported: Vec<u8> = exports
        .iter()
        .flat_map(|export| [name(export), vec![0x05, 0, 0]].concat())
        .collect();
    wasm.extend(section(11, [&[leb(exports.len())][..], &exported].concat()));
    wasm
}

fn manifest(version: &str) -> Vec<u8> {
    format!("id = \"plug\"\nname = \"Plug\"\nversion = \"{version}\"\n").into_bytes()
}

fn labelled(version: &str, icon: Option<&str>) -> String {
    let icon = icon.map_or_else(String::new, |key| format!("icon = '{key}'\n"));
    format!(
        "id = \"plug\"\nname = \"Plug\"\nversion = \"{version}\"\nsummary = \"  Tidy {version}  \"\n{icon}"
    )
}

const LIFECYCLE: &str = "hestia:kernel/lifecycle@0.1.0";
const SECRETS: &str = "hestia:kernel/secrets@0.1.0";

fn source(dir: &Path, version: &str, imports: &[&str]) -> Source {
    Source {
        dir: dir.to_owned(),
        manifest: manifest(version),
        wasm: Some(component(imports, &[LIFECYCLE])),
        icon: None,
        readme: None,
        bundle: Bundle::default(),
    }
}

fn png(width: u32, height: u32) -> Vec<u8> {
    [
        &b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"[..],
        &width.to_be_bytes(),
        &height.to_be_bytes(),
        &[8, 6, 0, 0, 0],
    ]
    .concat()
}

fn keys() -> minisign::KeyPair {
    minisign::KeyPair::generate_unencrypted_keypair().expect("a key pair")
}

fn key_file(dir: &Path, name: &str, pair: &minisign::KeyPair) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, pair.sk.to_box(None).expect("a key box").to_string()).expect("write");
    path
}

#[test]
fn check_holds_the_build_to_the_lockfile_and_shows_what_differs() {
    let home = tempfile::tempdir().expect("a directory");
    let table = kernel::table();
    let bare = source(home.path(), "1.0.0", &[]);

    let missing = review(&table, &bare, false, false);
    assert!(missing.errors[0].contains(LOCK), "{:?}", missing.errors);

    assert!(review(&table, &bare, false, true).errors.is_empty());
    assert!(review(&table, &bare, false, false).errors.is_empty());

    let grown = source(home.path(), "1.0.0", &[SECRETS]);
    let differs = review(&table, &grown, false, false);
    let diff = differs.errors.join("\n");
    assert!(diff.contains("+ \"secrets\" = {}"), "{diff}");

    let broken = Source {
        manifest: b"id = 3".to_vec(),
        wasm: Some(b"not a component".to_vec()),
        ..source(home.path(), "1.0.0", &[])
    };
    assert_eq!(review(&table, &broken, false, false).errors.len(), 2);

    for summary in ["", "two\nlines", &"x".repeat(201)] {
        let unreadable = Source {
            manifest: format!(
                "{}summary = {summary:?}\n",
                String::from_utf8_lossy(&bare.manifest)
            )
            .into_bytes(),
            ..source(home.path(), "1.0.0", &[])
        };
        let errors = review(&table, &unreadable, false, false).errors;
        assert!(errors[0].contains("summary"), "{summary:?}: {errors:?}");
    }
}

#[test]
fn a_package_is_signed_for_the_kernel_and_refuses_unstable_imports() {
    let home = tempfile::tempdir().expect("a directory");
    let author = keys();
    let project = source(home.path(), "1.0.0", &[]);
    review(&kernel::table(), &project, false, true);
    let secret = super::key::load(&key_file(home.path(), "author.key", &author)).expect("key");

    let packed = package(&kernel::table(), &project, &secret).expect("a package");
    let archive = Hplugin::read(&packed.archive).expect("three entries");
    let signer = kernel::Signer::parse(&author.pk.to_base64()).expect("a key");
    archive.verify(&signer, "plug", "1.0.0").expect("signed");
    assert!(String::from_utf8_lossy(&archive.manifest).contains("api = \"0.1.0\""));

    let preview = Table::new(
        vec![
            ("hestia:kernel/lifecycle", None),
            ("hestia:kernel/preview", None),
        ],
        vec![],
    )
    .versioned("hestia:kernel", "0.1.0")
    .stability(
        "hestia:kernel/preview",
        Stability::Unstable { feature: "preview" },
    );
    let unstable = source(home.path(), "1.0.0", &["hestia:kernel/preview@0.1.0"]);
    review(&preview, &unstable, true, true);
    let strict = review(&preview, &unstable, false, false);
    assert!(strict.errors[0].contains("unstable"), "{:?}", strict.errors);
    package(&preview, &unstable, &secret).expect_err("packing refuses it");
}

const PAGE: &str = "id = \"plug\"\nname = \"Plug\"\nversion = \"1.0.0\"\n\n[[contributes.pages]]\nid = \"home\"\ntitle = \"Plug\"\nslot = \"nav\"\n";

fn built_module(page: &str, interfaces: &[&str]) -> String {
    let mut packages = serde_json::json!({ "hestia:kernel": "0.1.0" });
    if !interfaces.is_empty() {
        packages["hestia:servers"] = "0.1.0".into();
    }
    serde_json::json!({
        "schemaVersion": 1,
        "ui": "0.1.0",
        "packages": packages,
        "interfaces": interfaces,
        "topics": [],
        "contributions": {
            "pages": { "nav": [page], "entry": [], "detail": [] },
            "actions": [],
            "widgets": []
        }
    })
    .to_string()
}

fn ui_project(dir: &Path, manifest: &str, entry: &[u8], module: &str, wasm: bool) -> Source {
    for (name, bytes) in [
        ("plugin.toml", manifest.as_bytes()),
        ("ui/index.js", entry),
        ("ui/hestia.json", module.as_bytes()),
        ("messages/en.json", br#"{"hello":"Hello"}"#),
    ] {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a directory");
        std::fs::write(path, bytes).expect("write");
    }
    Source {
        dir: dir.to_owned(),
        manifest: manifest.as_bytes().to_vec(),
        wasm: wasm.then(|| component(&[], &[LIFECYCLE])),
        icon: None,
        readme: None,
        bundle: Bundle::read_dir(dir).expect("a bundle"),
    }
}

const ENTRY: &[u8] = b"var HestiaModule = {};";
const SERVERS: &str = "hestia:servers/server-read";

#[test]
fn a_component_less_ui_module_is_locked_packed_signed_and_published() {
    let hub = Hub::new();
    let table = kernel::table();
    let dir = hub.home.path();
    let module = built_module("home", &[SERVERS]);
    let project = ui_project(dir, PAGE, ENTRY, &module, false);

    let unlocked = review(&table, &project, false, false);
    assert!(unlocked.errors[0].contains(LOCK), "{:?}", unlocked.errors);
    assert!(review(&table, &project, false, true).errors.is_empty());
    let lock = std::fs::read_to_string(dir.join(LOCK)).expect("the lockfile");
    assert!(lock.contains("\"servers:read\""), "{lock}");
    assert!(review(&table, &project, false, false).errors.is_empty());

    let stale = ui_project(dir, PAGE, ENTRY, &built_module("home", &[]), false);
    let diff = review(&table, &stale, false, false).errors.join("\n");
    assert!(diff.contains("- \"servers:read\""), "{diff}");
    let project = ui_project(dir, PAGE, ENTRY, &module, false);

    let file = hub.pack_source(&project);
    let archive = Hplugin::read(&std::fs::read(&file).expect("the package")).expect("readable");
    let signer = kernel::Signer::parse(&hub.author.pk.to_base64()).expect("a key");
    archive.verify(&signer, "plug", "1.0.0").expect("signed");
    assert!(archive.wasm.is_none());
    assert_eq!(archive.bundle.digest(), project.bundle.digest());
    assert!(archive.bundle.get("messages/en.json").is_some());
    assert!(String::from_utf8_lossy(&archive.manifest).contains("api = \"0.1.0\""));

    publish(&hub.args(Some(file), "1.0.0"), NOW).expect("a component-less package is published");
    assert_eq!(hub.accepted(1).plugins[0].releases.len(), 1);
}

#[test]
fn check_refuses_a_ui_module_the_frame_could_not_run() {
    let noise: Vec<u8> = (0..(entry::GZIP_MAX as u64) * 2)
        .scan(0x2545_f491_4f6c_dd1d_u64, |state, _| {
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            Some(b' ' + ((*state >> 24) % 95) as u8)
        })
        .collect();
    let good = built_module("home", &[]);
    let cases: [(&str, &[u8], String, &str, bool); 6] = [
        (
            "a dynamic import",
            b"load(import('./chunk.js'))",
            good.clone(),
            "dynamic import",
            false,
        ),
        (
            "an eval",
            b"var x = eval('1');",
            good.clone(),
            "eval()",
            false,
        ),
        (
            "a Function constructor",
            b"new Function('return 1')",
            good.clone(),
            "Function constructor",
            false,
        ),
        (
            "an oversize entry",
            &noise,
            good.clone(),
            "bytes gzipped",
            true,
        ),
        (
            "a page the module does not register",
            ENTRY,
            built_module("other", &[]),
            "does not register",
            true,
        ),
        (
            "a field hestia.json does not define",
            ENTRY,
            good.replace("\"ui\"", "\"extra\":1,\"ui\""),
            "ui/hestia.json is not valid",
            true,
        ),
    ];
    for (name, entry_bytes, module, expected, refused) in cases {
        let home = tempfile::tempdir().expect("a directory");
        let project = ui_project(home.path(), PAGE, entry_bytes, &module, false);
        let analysis = review(&kernel::table(), &project, false, true);
        let (found, other) = match refused {
            true => (analysis.errors, analysis.warnings),
            false => (analysis.warnings, analysis.errors),
        };
        assert!(
            found.iter().any(|line| line.contains(expected)),
            "{name}: {found:?}"
        );
        assert!(other.is_empty(), "{name}: {other:?}");
    }
    let home = tempfile::tempdir().expect("a directory");
    let project = ui_project(home.path(), PAGE, ENTRY, &good, false);
    assert!(review(&kernel::table(), &project, false, true)
        .errors
        .is_empty());
}

#[derive(clap::Parser)]
struct Scaffold {
    #[command(flatten)]
    args: super::scaffold::NewArgs,
}

#[test]
fn a_new_ui_project_holds_what_the_vite_plugin_writes_and_its_own_lockfile() {
    use clap::Parser;
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let checkout = checkout.to_str().expect("a path");
    for flag in ["--ui-only", "--ui"] {
        let refused =
            super::scaffold::files(&Scaffold::parse_from(["new", "demo", flag]).args, "v1.0.0")
                .expect_err("a UI module needs the SDK checkout");
        assert!(refused.to_string().contains("not distributed"), "{flag}");
    }
    for (flag, component) in [("--ui-only", false), ("--ui", true)] {
        let files = super::scaffold::files(
            &Scaffold::parse_from(["new", "demo", flag, "--sdk", checkout]).args,
            "v1.0.0",
        )
        .expect("a project");
        let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names.contains(&"Cargo.toml"), component, "{flag}");
        assert!(names.contains(&"ui-src/src/index.tsx"), "{flag}");

        let home = tempfile::tempdir().expect("a directory");
        for (name, text) in &files {
            let path = home.path().join(name);
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("a directory");
            std::fs::write(path, text).expect("write");
        }
        let manifest = std::fs::read_to_string(home.path().join("plugin.toml")).expect("manifest");
        let module = built_module("home", &[]);
        let project = ui_project(home.path(), &manifest, ENTRY, &module, component);
        let errors = review(&kernel::table(), &project, false, false).errors;
        assert!(errors.is_empty(), "{flag}: {errors:?}");
    }
}

#[test]
fn pack_signs_the_icon_the_manifest_names_and_check_refuses_one_that_does_not_fit() {
    let home = tempfile::tempdir().expect("a directory");
    let dir = home.path();
    std::fs::create_dir_all(dir.join("art")).expect("a directory");
    std::fs::write(dir.join("built.wasm"), component(&[], &[LIFECYCLE])).expect("write");
    let write_manifest = |key: &str| {
        let text = format!("id = \"plug\"\nname = \"Plug\"\nversion = \"1.0.0\"\nicon = '{key}'\n");
        std::fs::write(dir.join("plugin.toml"), text).expect("write");
    };
    let load = || {
        super::project::Where {
            dir: dir.to_owned(),
            wasm: Some(dir.join("built.wasm")),
        }
        .load()
    };

    let logo = png(64, 64);
    std::fs::write(dir.join("art/logo.png"), &logo).expect("write");
    write_manifest("art/logo.png");
    let project = load().expect("a project with an icon");
    review(&kernel::table(), &project, false, true);
    let author = keys();
    let secret = super::key::load(&key_file(dir, "author.key", &author)).expect("key");
    let packed = package(&kernel::table(), &project, &secret).expect("a package");
    let archive = Hplugin::read(&packed.archive).expect("four entries");
    let signer = kernel::Signer::parse(&author.pk.to_base64()).expect("a key");
    archive.verify(&signer, "plug", "1.0.0").expect("signed");
    assert_eq!(archive.icon.expect("the icon").bytes(), logo);

    std::fs::write(dir.join("art/logo.webp"), &logo).expect("write");
    std::fs::write(dir.join("art/wide.png"), png(64, 32)).expect("write");
    std::fs::write(dir.join("art/big.png"), vec![0; (256 << 10) + 1]).expect("write");
    std::fs::write(dir.join("art/note.png"), b"not an image").expect("write");
    for (key, expected) in [
        ("art/none.png", "cannot read the icon"),
        ("art/logo.webp", "not that kind of image"),
        ("art/wide.png", "must be square"),
        ("art/big.png", "larger than"),
        ("art/note.png", "neither a PNG nor a WebP"),
    ] {
        write_manifest(key);
        let error = format!("{:#}", load().err().expect(key));
        assert!(error.contains(expected), "{key}: {error}");
    }
}

struct Hub {
    home: tempfile::TempDir,
    repository: tempfile::TempDir,
    author: minisign::KeyPair,
    hub: minisign::KeyPair,
}

impl Hub {
    fn new() -> Self {
        Hub {
            home: tempfile::tempdir().expect("a directory"),
            repository: tempfile::tempdir().expect("a directory"),
            author: keys(),
            hub: keys(),
        }
    }

    fn pack(&self, version: &str, imports: &[&str]) -> std::path::PathBuf {
        self.pack_source(&source(self.home.path(), version, imports))
    }

    fn pack_source(&self, project: &Source) -> std::path::PathBuf {
        let secret =
            super::key::load(&key_file(self.home.path(), "author.key", &self.author)).expect("key");
        review(&kernel::table(), project, false, true);
        let packed = package(&kernel::table(), project, &secret).expect("a package");
        let file = self.home.path().join(&packed.file_name);
        std::fs::write(&file, packed.archive).expect("write");
        file
    }

    fn logo(&self) -> (Vec<u8>, Icon) {
        let dir = self.home.path();
        std::fs::create_dir_all(dir.join("art")).expect("a directory");
        let bytes = png(64, 64);
        std::fs::write(dir.join("art/logo.png"), &bytes).expect("write");
        let manifest = Manifest::parse(&labelled("1.0.0", Some("art/logo.png"))).expect("valid");
        let icon = Icon::project(dir, &manifest)
            .expect("an icon")
            .expect("named");
        (bytes, icon)
    }

    fn project(&self, version: &str, key: Option<&str>, icon: Option<Icon>) -> Source {
        Source {
            manifest: labelled(version, key).into_bytes(),
            icon,
            ..source(self.home.path(), version, &[])
        }
    }

    fn args(&self, package: Option<std::path::PathBuf>, version: &str) -> PublishArgs {
        PublishArgs {
            url: package
                .as_ref()
                .map(|_| format!("https://example.com/plugins/plug-{version}.hplugin")),
            package,
            repository: self.repository.path().to_owned(),
            key: key_file(self.home.path(), "hub.key", &self.hub),
            author: Some(self.author.pk.to_base64()),
            name: Some("hub".to_owned()),
            host: vec!["example.com".to_owned()],
            allow_widen: false,
            project: self.home.path().to_owned(),
            refresh: false,
            revoke: None,
            reason: None,
        }
    }

    fn accepted(&self, floor: u64) -> Index {
        let body = std::fs::read(self.repository.path().join("index.json")).expect("an index");
        let signature = std::fs::read_to_string(self.repository.path().join("index.json.minisig"))
            .expect("a signature");
        let signer = kernel::Signer::parse(&self.hub.pk.to_base64()).expect("a key");
        Index::verify(&body, &signature, &signer, "hub", floor, NOW).expect("the kernel accepts it")
    }
}

#[test]
fn publish_writes_an_index_the_kernel_accepts_and_stops_a_widening() {
    let hub = Hub::new();
    let first = hub.pack("1.0.0", &[]);
    publish(&hub.args(Some(first), "1.0.0"), NOW).expect("the first release");
    assert_eq!(hub.accepted(1).plugins[0].releases.len(), 1);

    let wider = hub.pack("1.1.0", &[SECRETS]);
    let refused = publish(&hub.args(Some(wider.clone()), "1.1.0"), NOW).expect_err("a widening");
    assert!(
        format!("{refused:#}").contains("--allow-widen"),
        "{refused:#}"
    );
    assert_eq!(hub.accepted(1).sequence, 1);

    let allowed = PublishArgs {
        allow_widen: true,
        ..hub.args(Some(wider), "1.1.0")
    };
    publish(&allowed, NOW).expect("allowed to widen");
    let index = hub.accepted(2);
    assert_eq!(index.plugins[0].releases.len(), 2);
    assert!(hub.repository.path().join("plug-1.1.0.hplugin").is_file());
}

#[test]
fn publish_lists_the_name_summary_and_icon_of_the_newest_release() {
    let hub = Hub::new();
    let (logo, icon) = hub.logo();
    let first = hub.pack_source(&hub.project("1.0.0", Some("art/logo.png"), Some(icon)));
    publish(&hub.args(Some(first), "1.0.0"), NOW).expect("the first release");

    let listing = hub.accepted(1).plugins.remove(0);
    let listed = listing.icon.expect("an icon");
    assert_eq!(
        (listing.name.as_str(), listing.summary.as_str()),
        ("Plug", "Tidy 1.0.0")
    );
    assert_eq!(
        listed.url,
        "https://example.com/plugins/plug-1.0.0.hplugin.icon.png"
    );
    assert_eq!(listed.sha256, hex::encode(Sha256::digest(&logo)));
    assert_eq!(listed.size, logo.len() as u64);
    let copied = std::fs::read(hub.repository.path().join("plug-1.0.0.hplugin.icon.png"));
    assert_eq!(copied.expect("the icon beside the release"), logo);

    let bare = hub.pack_source(&hub.project("1.1.0", None, None));
    publish(&hub.args(Some(bare), "1.1.0"), NOW).expect("a release without an icon");
    let listing = hub.accepted(2).plugins.remove(0);
    assert_eq!(listing.summary, "Tidy 1.1.0");
    assert!(listing.icon.is_none(), "the newest release speaks");

    let (_, again) = hub.logo();
    let older = hub.pack_source(&hub.project("1.0.5", Some("art/logo.png"), Some(again)));
    publish(&hub.args(Some(older), "1.0.5"), NOW).expect("an older release");
    let listing = hub.accepted(3).plugins.remove(0);
    assert_eq!(listing.summary, "Tidy 1.1.0", "an older release is silent");
    assert!(listing.icon.is_none());
    assert!(!hub
        .repository
        .path()
        .join("plug-1.0.5.hplugin.icon.png")
        .exists());

    let revoke = PublishArgs {
        revoke: Some("plug@1.1.0".to_owned()),
        ..hub.args(None, "")
    };
    publish(&revoke, NOW).expect("a revocation");
    let fix = hub.pack_source(&hub.project("1.0.9", None, None));
    publish(&hub.args(Some(fix), "1.0.9"), NOW).expect("a fix below the revoked version");
    assert_eq!(
        hub.accepted(5).plugins[0].summary,
        "Tidy 1.0.9",
        "a revoked release speaks for no one"
    );
}

#[test]
fn publish_refuses_a_file_name_another_release_or_icon_already_has() {
    let hub = Hub::new();
    let (_, icon) = hub.logo();
    let first = hub.pack_source(&hub.project("1.0.0", Some("art/logo.png"), Some(icon)));
    publish(&hub.args(Some(first), "1.0.0"), NOW).expect("the first release");

    for taken in ["plug-1.0.0.hplugin", "plug-1.0.0.hplugin.icon.png"] {
        let next = hub.pack("1.1.0", &[]);
        let clash = PublishArgs {
            url: Some(format!("https://example.com/plugins/{taken}")),
            ..hub.args(Some(next), "1.1.0")
        };
        let error = publish(&clash, NOW).expect_err(taken);
        assert!(
            format!("{error:#}").contains("already the file"),
            "{taken}: {error:#}"
        );
        assert_eq!(hub.accepted(1).sequence, 1, "{taken}");
    }
}

#[test]
fn publish_refuses_a_package_whose_icon_and_manifest_disagree() {
    let cases = [
        (
            "a key without an icon",
            Some("art/logo.png"),
            false,
            "does not carry",
        ),
        ("an icon without a key", None, true, "does not name"),
        (
            "an extension that is not the format",
            Some("art/logo.webp"),
            true,
            "not that kind",
        ),
    ];
    for (case, key, carries, expected) in cases {
        let hub = Hub::new();
        let (_, icon) = hub.logo();
        let packed = hub.pack_source(&hub.project("1.0.0", key, carries.then_some(icon)));
        let error = publish(&hub.args(Some(packed), "1.0.0"), NOW).expect_err(case);
        assert!(format!("{error:#}").contains(expected), "{case}: {error:#}");
        assert!(!hub.repository.path().join("index.json").exists(), "{case}");
    }
}

#[test]
fn publish_refuses_what_the_repository_or_the_package_cannot_vouch_for() {
    let hub = Hub::new();
    let first = hub.pack("1.0.0", &[]);
    publish(&hub.args(Some(first.clone()), "1.0.0"), NOW).expect("the first release");
    let second = hub.pack("1.1.0", &[]);
    let refuse = |args: PublishArgs, expected: &str| {
        let error = format!("{:#}", publish(&args, NOW).expect_err(expected));
        assert!(error.contains(expected), "{expected}: {error}");
    };

    refuse(
        PublishArgs {
            author: Some(keys().pk.to_base64()),
            ..hub.args(Some(second.clone()), "1.1.0")
        },
        "another author key",
    );
    refuse(hub.args(Some(first), "1.0.0"), "already published");
    refuse(
        PublishArgs {
            host: Vec::new(),
            url: Some("https://elsewhere.example/plug-1.1.0.hplugin".to_owned()),
            ..hub.args(Some(second.clone()), "1.1.0")
        },
        "--host elsewhere.example",
    );
    for (url, expected) in [
        ("https://example.com/index.json", "file name"),
        ("https://example.com/p.hplugin?x=1", "query"),
        ("https://example.com", "file name"),
    ] {
        refuse(
            PublishArgs {
                url: Some(url.to_owned()),
                ..hub.args(Some(second.clone()), "1.1.0")
            },
            expected,
        );
    }
    let mut named = hub.args(None, "");
    named.name = Some("Not Valid".to_owned());
    named.refresh = true;
    std::fs::remove_file(hub.repository.path().join("index.json")).expect("remove");
    refuse(named, "not a valid repository name");

    let fresh = Hub::new();
    publish(&fresh.args(Some(fresh.pack("1.0.0", &[])), "1.0.0"), NOW).expect("a release");
    let index = fresh.repository.path().join("index.json");
    let tampered = std::fs::read_to_string(&index)
        .expect("an index")
        .replace("\"hosts\": [", "\"hosts\": [\"evil.example\", ");
    std::fs::write(&index, tampered).expect("write");
    let mut next = fresh.args(Some(fresh.pack("1.1.0", &[])), "1.1.0");
    next.host.clear();
    refuse(next, "not signed by this key");

    let stale = Hub::new();
    publish(&stale.args(Some(stale.pack("1.0.0", &[])), "1.0.0"), NOW).expect("a release");
    std::fs::write(
        stale.repository.path().join("plug-1.0.0.hplugin"),
        b"swapped",
    )
    .expect("write");
    refuse(
        stale.args(Some(stale.pack("1.1.0", &[])), "1.1.0"),
        "not the package the index lists",
    );

    let locked = Hub::new();
    let package = locked.pack("1.0.0", &[]);
    std::fs::write(locked.home.path().join(LOCK), "api = \"0.1.0\"\n").expect("write");
    refuse(
        locked.args(Some(package), "1.0.0"),
        "asks for something other than plugin.grant",
    );
}

#[test]
fn a_refresh_and_a_revocation_sign_an_index_the_kernel_accepts() {
    let hub = Hub::new();
    publish(&hub.args(Some(hub.pack("1.0.0", &[])), "1.0.0"), NOW).expect("a release");
    publish(&hub.args(Some(hub.pack("1.1.0", &[])), "1.1.0"), NOW).expect("a release");

    let before = hub.accepted(2);
    let later = NOW + 20 * 24 * 3600;
    let refresh = PublishArgs {
        refresh: true,
        ..hub.args(None, "")
    };
    publish(&refresh, later).expect("a refresh");
    let refreshed = Index::verify(
        &std::fs::read(hub.repository.path().join("index.json")).expect("index"),
        &std::fs::read_to_string(hub.repository.path().join("index.json.minisig"))
            .expect("signature"),
        &kernel::Signer::parse(&hub.hub.pk.to_base64()).expect("a key"),
        "hub",
        3,
        later,
    )
    .expect("the kernel accepts it");
    assert!(refreshed.expires > before.expires);

    let revoke = PublishArgs {
        revoke: Some("plug@1.1.0".to_owned()),
        reason: Some("broken".to_owned()),
        ..hub.args(None, "")
    };
    publish(&revoke, later).expect("a revocation");
    let body = std::fs::read(hub.repository.path().join("index.json")).expect("index");
    let signature = std::fs::read_to_string(hub.repository.path().join("index.json.minisig"))
        .expect("signature");
    let signer = kernel::Signer::parse(&hub.hub.pk.to_base64()).expect("a key");
    let revoked = Index::verify(&body, &signature, &signer, "hub", 4, later).expect("accepted");
    assert!(revoked.revocation("plug", "1.1.0").is_some());
    assert!(revoked.release("plug", "1.1.0").is_none(), "never served");
    assert!(revoked.release("plug", "1.0.0").is_some());
    let unknown = PublishArgs {
        revoke: Some("plug@9.9.9".to_owned()),
        ..hub.args(None, "")
    };
    publish(&unknown, later).expect_err("only a published release can be revoked");
}

#[test]
fn the_lockfile_is_the_same_on_every_platform_and_pins_what_a_review_needs() {
    let manifest = Manifest::parse(
        r#"
id = "plug"
name = "Plug"
version = "1.0.0"
[permissions."network:connect"]
hosts = ["a.example", "*.cdn.example"]
unhashed = ["a.example"]
[permissions."process:spawn"]
programs = [
  { path = '/usr/bin/tool', args = ['--say', 'he said "hi"', 'a\b'], os = 'linux' },
  { path = 'C:\tools\t.exe', os = 'windows' },
]
[permissions."ipc:connect"]
endpoints = ['/run/a.sock', '\\.\pipe\a']
[permissions."secrets"]
optional = true
[[schedules]]
id = "nightly"
every = "1d"
[dependencies]
base = "^0.1"
"#,
    )
    .expect("a manifest");
    let shape = Shape {
        imports: [
            "wasi:http/types@0.2.6",
            "wasi:http/outgoing-handler@0.2.6",
            "hestia:kernel/programs@0.1.0",
            "hestia:kernel/ipc@0.1.0",
            "hestia:kernel/secrets@0.1.0",
            "hestia:servers/types@0.1.0",
        ]
        .map(String::from)
        .to_vec(),
        exports: [LIFECYCLE, "hestia:kernel/on-schedule@0.1.0"]
            .map(String::from)
            .to_vec(),
        ..Shape::default()
    };
    assert_eq!(quote("a\u{7f}\"\\"), r#""a\u007F\"\\""#);
    let mut grant =
        kernel::derive_everywhere(&kernel::table(), &manifest, &shape).expect("a grant");
    grant
        .permissions
        .iter_mut()
        .find(|p| p.permission == "ipc:connect")
        .expect("ipc")
        .entries = true;
    let rendered = Lock::of(&manifest, &grant, &shape, Some("0.1.0".to_owned())).render();
    let expected = r##"# plugin.grant - written by `hestia plugin check --update-grant`, committed, never edited by hand
api = "0.1.0"
requires = ["hestia:servers"]
imports = ["hestia:servers/types@0.1.0"]

[permissions]
"ipc:connect" = { entries = true, endpoints = ["/run/a.sock", "\\\\.\\pipe\\a"] }
"network:connect" = { hosts = ["*.cdn.example", "a.example"], unhashed = ["a.example"] }
"process:spawn" = { programs = [{ path = "/usr/bin/tool", args = ["--say", "he said \"hi\"", "a\\b"], os = "linux" }, { path = "C:\\tools\\t.exe", args = [], os = "windows" }] }
"secrets" = { optional = true }

[dependencies]
"base" = "^0.1"

[schedules]
"nightly" = "1d"

[contributes]
exports = ["hestia:kernel/lifecycle@0.1.0", "hestia:kernel/on-schedule@0.1.0"]
"##;
    assert_eq!(rendered, expected);
    let parsed: Lock = toml::from_str(&rendered).expect("the file is TOML");
    assert_eq!(
        parsed,
        Lock::of(&manifest, &grant, &shape, Some("0.1.0".to_owned()))
    );
}

#[test]
fn the_check_derives_against_the_tables_of_the_built_in_packages() {
    let table = kernel::table();
    let cases = [
        (
            "hestia:servers",
            "hestia:servers/before-server-start@0.1.0",
            true,
            "servers:patch",
            Some(("jvm", "-Xmx")),
            Some("-javaagent"),
        ),
        (
            "hestia:instances",
            "hestia:instances/before-launch@0.1.0",
            true,
            "instances:patch",
            Some(("jvm", "-Xmx")),
            Some("-javaagent"),
        ),
        (
            "hestia:servers",
            "hestia:servers/server-files-read@0.1.0",
            false,
            "servers:files-read",
            Some(("paths", "mods")),
            None,
        ),
        (
            "hestia:content",
            "hestia:content/before-content-install@0.1.0",
            true,
            "content:guard",
            None,
            None,
        ),
    ];
    for (package, interface, exported, permission, scoped, refused) in cases {
        let manifest = |value: Option<&str>| {
            let scope = scoped
                .zip(value)
                .map(|((kind, _), value)| format!("{kind} = [\"{value}\"]\n"))
                .unwrap_or_default();
            Manifest::parse(&format!(
                "id = \"plug\"\nname = \"Plug\"\nversion = \"1.0.0\"\n[permissions.\"{permission}\"]\n{scope}"
            ))
            .expect("a manifest")
        };
        let named = vec![interface.to_owned()];
        let shape = match exported {
            true => Shape {
                imports: Vec::new(),
                exports: named,
                ..Shape::default()
            },
            false => Shape {
                imports: named,
                exports: Vec::new(),
                ..Shape::default()
            },
        };
        let value = scoped.map(|(_, value)| value);
        let grant = kernel::derive_everywhere(&table, &manifest(value), &shape).expect("a grant");
        assert_eq!(grant.requires, [package], "{permission}");
        let granted = &grant.permissions[0];
        assert_eq!(granted.permission, permission);
        assert_eq!(
            granted.scope.as_ref().map(|scope| scope.values.clone()),
            value.map(|value| vec![value.to_owned()])
        );
        if let Some(refused) = refused {
            assert!(
                kernel::derive_everywhere(&table, &manifest(Some(refused)), &shape).is_err(),
                "{permission} takes only what Hestia allows"
            );
        }
        assert!(granted.entries, "{permission} takes the user's entries");
    }
}
