use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, Weak};

use kernel::{
    Bundle, BundleError, CatalogueError, ContributeError, Hplugin, Invocation, Limits,
    ManifestError, ModuleError, PackageError, PluginError, Plugins, Sandbox, Services, Signer,
    TrustError, UiModule,
};
use proto::error::{ErrorInfo, Unsupported};
use proto::plugin::{PluginState, PluginUiFetchParams};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;

mod fixture {
    #[path = "cache.rs"]
    pub mod cache;
    #[path = "files.rs"]
    pub mod files;
    #[path = "guest.rs"]
    pub mod guest;
    #[path = "package.rs"]
    pub mod package;
    #[path = "service.rs"]
    pub mod service;
    #[path = "workspace.rs"]
    pub mod workspace;
}
use fixture::{
    cache::cache_entry, files::Files, guest::guest, package::Package, service::service_guest,
    workspace::scratch,
};

const MODULE: &str = include_str!("fixture/hestia.json");
const SERVERS: Package = Package {
    id: "servers",
    name: "Servers",
    provides: kernel::tables::servers::PACKAGE,
};
const CONTRIBUTES: &str = "\
    [[contributes.pages]]\nid = \"overview\"\ntitle = \"Overview\"\nslot = \"nav\"\n\
    [[contributes.pages]]\nid = \"health\"\ntitle = \"Health\"\nslot = \"entry\"\nkind = \"server\"\n\
    [[contributes.actions]]\nid = \"rescan\"\ntitle = \"Rescan\"\ntarget = \"library\"\n\
    [[contributes.widgets]]\nid = \"status\"\ntitle = \"Status\"\ntarget = \"library\"\n";

fn manifest(top: &str) -> String {
    format!("id = \"ui\"\nname = \"ui\"\nversion = \"1.0.0\"\n{top}{CONTRIBUTES}")
}
const MEMBERS: [(&str, &str); 5] = [
    ("ui/hestia.json", MODULE),
    ("ui/index.js", "export default {}"),
    ("assets/logo.svg", "<svg/>"),
    ("messages/en.json", r#"{"greeting":"Hello"}"#),
    ("messages/fr.json", r#"{"greeting":"Bonjour"}"#),
];

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn bundle_of(members: &[(&str, &str)]) -> Bundle {
    let mut bundle = Bundle::default();
    for (name, text) in members {
        bundle.insert(name, text.as_bytes().to_vec()).unwrap();
    }
    bundle
}

fn sign(keys: &minisign::KeyPair, statement: &[u8]) -> String {
    minisign::sign(
        Some(&keys.pk),
        &keys.sk,
        Cursor::new(statement),
        Some("hestia-hplugin"),
        None,
    )
    .unwrap()
    .to_string()
}

fn zip_of(entries: &[(&str, &[u8], Option<u32>)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    for (name, bytes, link) in entries {
        match link {
            Some(_) => zip
                .add_symlink(*name, String::from_utf8_lossy(bytes), options)
                .unwrap(),
            None => {
                zip.start_file(*name, options).unwrap();
                zip.write_all(bytes).unwrap();
            }
        }
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn the_signature_covers_the_bundle_and_a_component_less_package_signs_a_dash_for_its_wasm() {
    let keys = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
    let author = Signer::parse(&keys.pk.to_base64()).unwrap();
    let text = manifest("");
    let manifest = text.as_bytes();
    let bundle = bundle_of(&MEMBERS);

    let statement = kernel::statement("ui", "1.0.0", manifest, None, None, None, &bundle);
    let mut sorted = MEMBERS;
    sorted.sort();
    let mut lines = Sha256::new();
    for (name, text) in sorted {
        lines.update(name.as_bytes());
        lines.update([0]);
        lines.update(sha(text.as_bytes()));
        lines.update(b"\n");
    }
    assert_eq!(
        String::from_utf8(statement.clone()).unwrap(),
        format!(
            "hestia-hplugin-v1\nui\n1.0.0\n{}\n-\n-\n-\n{}\n",
            sha(manifest),
            hex::encode(lines.finalize())
        ),
        "the signed statement is pinned"
    );

    let signature = sign(&keys, &statement);
    let packed = Hplugin::pack(manifest, None, None, None, &bundle, &signature).unwrap();
    let read = Hplugin::read(&packed).unwrap();
    assert!(read.wasm.is_none());
    read.verify(&author, "ui", "1.0.0").unwrap();
    assert!(
        matches!(
            read.verify(&author, "ui", "1.0.1"),
            Err(TrustError::PackageSignature)
        ),
        "a signature is bound to its version"
    );

    let mut changed = MEMBERS.to_vec();
    changed[1] = ("ui/index.js", "export default { evil: true }");
    let mut added = MEMBERS.to_vec();
    added.push(("assets/extra.svg", "<svg/>"));
    let mut removed = MEMBERS.to_vec();
    removed.remove(2);
    for (case, members) in [
        ("a changed member", changed),
        ("an added member", added),
        ("a removed member", removed),
    ] {
        let altered = bundle_of(&members);
        let archive = Hplugin::pack(manifest, None, None, None, &altered, &signature).unwrap();
        assert!(
            matches!(
                Hplugin::read(&archive)
                    .unwrap()
                    .verify(&author, "ui", "1.0.0"),
                Err(TrustError::PackageSignature)
            ),
            "{case}"
        );
    }

    let wasm = b"\0asm\x0d\0\x01\0";
    let with_component =
        Hplugin::pack(manifest, Some(wasm), None, None, &bundle, &signature).unwrap();
    assert!(
        Hplugin::read(&with_component)
            .unwrap()
            .verify(&author, "ui", "1.0.0")
            .is_err(),
        "a component added to a component-less package"
    );

    let wasm_only = kernel::statement(
        "ui",
        "1.0.0",
        manifest,
        Some(wasm),
        None,
        None,
        &Bundle::default(),
    );
    assert!(
        String::from_utf8(wasm_only)
            .unwrap()
            .ends_with("\n-\n-\n-\n"),
        "no bundle signs a dash"
    );

    let catalogue = bundle_of(&MEMBERS[3..]);
    let statement = kernel::statement("ui", "1.0.0", manifest, Some(wasm), None, None, &catalogue);
    let signature = sign(&keys, &statement);
    let packed = Hplugin::pack(manifest, Some(wasm), None, None, &catalogue, &signature).unwrap();
    let read = Hplugin::read(&packed).unwrap();
    read.verify(&author, "ui", "1.0.0").unwrap();
    assert_eq!(
        read.bundle.members().count(),
        2,
        "a component with a catalogue and no ui/"
    );
}

#[test]
fn an_archive_with_a_bundle_is_read_under_path_size_and_member_rules() {
    let text = manifest("");
    let toml = text.as_bytes();
    let signature = b"sig".as_slice();
    let head = |extra: &[(&str, &[u8], Option<u32>)]| {
        let mut entries: Vec<(&str, &[u8], Option<u32>)> = vec![
            ("plugin.toml", toml, None),
            ("plugin.minisig", signature, None),
        ];
        entries.extend_from_slice(extra);
        zip_of(&entries)
    };
    let module: &[u8] = MODULE.as_bytes();
    let (x, target, empty): (&[u8], &[u8], &[u8]) = (b"x", b"/etc/passwd", b"{}");

    assert!(Hplugin::read(&head(&[("ui/hestia.json", module, None)])).is_ok());

    let big = vec![0u8; (kernel::BUNDLE_MAX + 1) as usize];
    let half = vec![0u8; (kernel::BUNDLE_MAX / 4 * 3) as usize];
    let names: Vec<String> = (0..=kernel::BUNDLE_MEMBERS_MAX)
        .map(|n| format!("assets/{n}.txt"))
        .collect();
    let many: Vec<(&str, &[u8], Option<u32>)> =
        names.iter().map(|name| (name.as_str(), x, None)).collect();
    let with_module = |extra: &[(&str, &[u8], Option<u32>)]| {
        let mut entries = vec![("ui/hestia.json", module, None)];
        entries.extend_from_slice(extra);
        head(&entries)
    };
    let refused: Vec<(&str, Vec<u8>)> = vec![
        (
            "no component and no module",
            head(&[("assets/a.txt", x, None)]),
        ),
        ("a path with ..", with_module(&[("ui/../x.js", x, None)])),
        ("an absolute path", with_module(&[("/ui/x.js", x, None)])),
        ("a backslash", with_module(&[("ui\\x.js", x, None)])),
        (
            "a name that differs only in case",
            with_module(&[("ui/A.js", x, None), ("ui/a.js", x, None)]),
        ),
        (
            "names NTFS folds together",
            with_module(&[("ui/\u{3c2}.js", x, None), ("ui/\u{3c3}.js", x, None)]),
        ),
        ("an 8.3 alias", with_module(&[("ui/hestia~1.jso", x, None)])),
        (
            "a member the package has no place for",
            with_module(&[("src/x.rs", x, None)]),
        ),
        (
            "a symlink",
            with_module(&[("ui/x.js", target, Some(0o120777))]),
        ),
        (
            "a catalogue not named for a locale",
            with_module(&[("messages/Not A Tag.json", empty, None)]),
        ),
        (
            "an oversize bundle",
            with_module(&[("assets/big.bin", big.as_slice(), None)]),
        ),
        (
            "members that are small alone and oversize together",
            with_module(&[
                ("assets/a.bin", half.as_slice(), None),
                ("assets/b.bin", half.as_slice(), None),
            ]),
        ),
        ("too many members", with_module(&many)),
    ];
    for (case, archive) in refused {
        assert!(
            matches!(Hplugin::read(&archive), Err(TrustError::Archive(_))),
            "{case}"
        );
    }
    assert!(matches!(
        Hplugin::read(&vec![0u8; (69 << 20) + 1]),
        Err(TrustError::Archive(_))
    ));
}

#[test]
fn hestia_json_parses_round_trips_and_refuses_what_it_cannot_read() {
    let module = UiModule::parse(MODULE.as_bytes()).unwrap();
    assert_eq!(module.ui, "0.1.0");
    assert_eq!(module.packages["hestia:servers"], "0.1.0");
    assert_eq!(module.topics, ["hestia:servers/on-server-changed"]);
    assert_eq!(module.contributions.pages.entry, ["health"]);
    assert_eq!(
        common::schema::encode(&module).unwrap(),
        serde_json::from_str::<Value>(MODULE).unwrap(),
        "what is written is what is read"
    );

    let fixture: Value = serde_json::from_str(MODULE).unwrap();
    let edit = |change: &dyn Fn(&mut Value)| {
        let mut value = fixture.clone();
        change(&mut value);
        UiModule::parse(value.to_string().as_bytes())
    };
    let refused = [
        ("an unknown field", edit(&|v| v["extra"] = json!(1))),
        ("a newer schema", edit(&|v| v["schemaVersion"] = json!(2))),
        (
            "a ui that is not 0.y.z",
            edit(&|v| v["ui"] = json!("1.0.0")),
        ),
        (
            "no kernel package",
            edit(&|v| {
                v["packages"]
                    .as_object_mut()
                    .unwrap()
                    .remove("hestia:kernel");
            }),
        ),
        (
            "an interface of an unlisted package",
            edit(&|v| v["interfaces"] = json!(["hestia:other/x"])),
        ),
        (
            "a page registered twice",
            edit(&|v| v["contributions"]["pages"]["nav"] = json!(["a", "a"])),
        ),
        (
            "an id that is no plain name",
            edit(&|v| v["contributions"]["widgets"] = json!(["Up"])),
        ),
    ];
    for (case, outcome) in refused {
        assert!(outcome.is_err(), "{case}");
    }
    type Check = fn(&ModuleError) -> bool;
    let hook: Check = |e| matches!(e, ModuleError::Hook(_));
    let provider: Check = |e| matches!(e, ModuleError::Provider(_));
    let wasm_only: Check = |e| matches!(e, ModuleError::WasmOnly(_));
    let unknown: Check = |e| matches!(e, ModuleError::Unknown(_));
    let topic_listed: Check = |e| matches!(e, ModuleError::TopicAsInterface(_));
    let not_a_topic: Check = |e| matches!(e, ModuleError::Topic(_));
    let mut cases: Vec<(&str, &str, String, Check)> = [
        ("a hook", "interfaces", "servers/before-server-start", hook),
        ("a provider", "interfaces", "kernel/lifecycle", provider),
        (
            "an unknown interface",
            "interfaces",
            "servers/nope",
            unknown,
        ),
        (
            "a topic in interfaces",
            "interfaces",
            "servers/on-server-changed",
            topic_listed,
        ),
        ("an unknown topic", "topics", "servers/on-nope", unknown),
        (
            "a hook in topics",
            "topics",
            "servers/before-server-start",
            not_a_topic,
        ),
        (
            "an import in topics",
            "topics",
            "servers/server-manage",
            not_a_topic,
        ),
    ]
    .into_iter()
    .map(|(case, field, name, check)| (case, field, format!("hestia:{name}"), check))
    .collect();
    let wasm_only_imports = [
        "secrets", "programs", "ipc", "download", "data", "jobs", "log", "progress", "badge",
    ]
    .map(|name| format!("hestia:kernel/{name}"))
    .into_iter()
    .chain(["wasi:http/types".to_owned()]);
    for name in wasm_only_imports {
        cases.push(("a WASM-only import", "interfaces", name, wasm_only));
    }
    for (case, field, name, check) in cases {
        let outcome = edit(&|v| {
            let package = name.split_once('/').map_or("", |(package, _)| package);
            if v["packages"].get(package).is_none() {
                v["packages"][package] = json!("0.2.0");
            }
            v[field] = json!([name]);
        });
        let error = outcome.expect_err(case);
        assert!(check(&error), "{case} {name}: {error:?}");
    }
}

fn sandbox(home: &Path) -> Arc<Sandbox> {
    Arc::new(
        Sandbox::new(
            scratch().join("plugin-cache"),
            &scratch().join("plugin-cache.key"),
            Limits::default(),
        )
        .expect("sandbox")
        .with_services(Arc::new(Files(home.to_owned()))),
    )
}

fn plugins(home: &Path) -> Plugins {
    Plugins::new(home, vec![Arc::new(SERVERS)], Some(sandbox(home)))
        .unwrap()
        .with_developer(true)
}

fn package(
    home: &Path,
    manifest: &str,
    members: &[(&str, &str)],
    component: Option<PathBuf>,
) -> PathBuf {
    let dir = home.join("pkg");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("plugin.toml"), manifest).unwrap();
    for (name, text) in members {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    if let Some(component) = component {
        std::fs::copy(component, dir.join("plugin.wasm")).unwrap();
    }
    dir
}

async fn install_ui_plugin(home: &Path) -> Arc<Plugins> {
    install_ui_into(Arc::new(plugins(home)), home).await
}

async fn install_ui_into(plugins: Arc<Plugins>, home: &Path) -> Arc<Plugins> {
    install_module(plugins, home, MODULE).await
}

async fn install_module(plugins: Arc<Plugins>, home: &Path, module: &str) -> Arc<Plugins> {
    let mut members = MEMBERS;
    members[0].1 = module;
    let dir = package(home, &manifest(""), &members, None);
    let inspection = plugins.inspect(&dir).await.unwrap();
    let choice = proto::plugin::Choice {
        entries: proto::plugin::EntryScope {
            all: true,
            ids: Vec::new(),
        },
        ..Default::default()
    };
    plugins
        .install(&dir, &inspection.approval_digest, choice)
        .await
        .unwrap();
    plugins
}

#[tokio::test]
async fn a_ui_subscription_ends_with_its_unsubscribe_or_its_owner_and_only_its_owner_may_end_it() {
    let home = tempfile::tempdir().unwrap();
    let plugins = install_ui_plugin(home.path()).await;
    let topic = "hestia:servers/on-server-changed";

    let mut sub = plugins.ui_subscribe(7, "ui", topic).unwrap();
    plugins.server_changed("alpha");
    assert_eq!(sub.events.try_recv().unwrap(), json!({ "server": "alpha" }));
    assert!(sub.events.try_recv().is_err(), "one event, one delivery");

    plugins.ui_unsubscribe(8, sub.id);
    plugins.server_changed("alpha");
    assert!(sub.events.try_recv().is_ok(), "another owner cannot end it");
    plugins.ui_unsubscribe(7, sub.id);
    plugins.server_changed("alpha");
    assert!(
        matches!(
            sub.events.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected)
        ),
        "unsubscribed"
    );

    let mut sub = plugins.ui_subscribe(7, "ui", topic).unwrap();
    plugins.ui_drop_owner(7);
    plugins.server_changed("alpha");
    assert!(
        matches!(
            sub.events.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected)
        ),
        "a closed session drops what it held"
    );
}

struct Hanging;

impl kernel::HostCalls for Hanging {
    fn call<'a>(
        &'a self,
        _: &'a kernel::Chain,
        _: &'static str,
        _: Value,
        _: &'a [proto::error::EntryTarget],
    ) -> kernel::Reply<'a> {
        Box::pin(std::future::pending())
    }

    fn run_job<'a>(
        &'a self,
        chain: &'a kernel::Chain,
        channel: &'static str,
        params: Value,
        touched: &'a [proto::error::EntryTarget],
    ) -> kernel::Reply<'a> {
        self.call(chain, channel, params, touched)
    }

    fn created<'a>(
        &'a self,
        _: &'a kernel::Chain,
        _: &'a [proto::error::EntryTarget],
    ) -> kernel::Settled<'a> {
        Box::pin(async {})
    }
}

#[tokio::test]
async fn a_ui_call_waits_at_most_its_contracts_timeout() {
    let home = tempfile::tempdir().unwrap();
    let sandbox = sandbox(home.path());
    sandbox.set_calls(Arc::new(Hanging));
    let plugins = Plugins::new(home.path(), vec![Arc::new(SERVERS)], Some(sandbox))
        .unwrap()
        .with_developer(true);
    let plugins = install_ui_into(Arc::new(plugins), home.path()).await;

    tokio::time::pause();
    let answer = plugins
        .ui_call("ui", "hestia:servers/server-read", "list", vec![])
        .await;
    assert!(
        matches!(
            &answer,
            Err(kernel::UiFailure::Refused(proto::plugin::PluginFault::Failed(why)))
                if why.contains("timed out")
        ),
        "{answer:?}"
    );
}

fn is_busy<T>(outcome: Result<T, kernel::UiFailure>) -> bool {
    matches!(
        outcome,
        Err(kernel::UiFailure::Refused(proto::plugin::PluginFault::Busy))
    )
}

#[tokio::test]
async fn a_long_ui_call_has_a_pool_of_two_of_its_own_and_never_costs_a_short_call_its_slot() {
    let home = tempfile::tempdir().unwrap();
    let sandbox = sandbox(home.path());
    sandbox.set_calls(Arc::new(Hanging));
    let plugins = Plugins::new(home.path(), vec![Arc::new(SERVERS)], Some(sandbox))
        .unwrap()
        .with_developer(true);
    let mut module: Value = serde_json::from_str(MODULE).unwrap();
    module["interfaces"]
        .as_array_mut()
        .unwrap()
        .push(json!("hestia:servers/server-backup"));
    let plugins = install_module(Arc::new(plugins), home.path(), &module.to_string()).await;

    let backup = |server: &'static str| {
        let plugins = plugins.clone();
        async move {
            plugins
                .ui_call(
                    "ui",
                    "hestia:servers/server-backup",
                    "create",
                    vec![json!(server)],
                )
                .await
        }
    };
    let hanging = [tokio::spawn(backup("a")), tokio::spawn(backup("b"))];
    tokio::task::yield_now().await;
    assert!(hanging.iter().all(|call| !call.is_finished()));

    let third = tokio::time::timeout(std::time::Duration::from_secs(5), backup("c")).await;
    assert!(is_busy(third.expect("a third long call answers at once")));
    let short = plugins
        .ui_call(
            "ui",
            "hestia:kernel/messages",
            "text",
            vec![json!("key"), json!([])],
        )
        .await;
    assert_eq!(short.unwrap(), json!("key"), "a short call still answers");
}

#[tokio::test]
async fn a_plugin_holds_at_most_64_ui_subscriptions_per_connection_and_each_spends_a_call_token() {
    let home = tempfile::tempdir().unwrap();
    let plugins = install_ui_plugin(home.path()).await;
    let topic = "hestia:servers/on-server-changed";
    let subscribe = |owner| plugins.ui_subscribe(owner, "ui", topic);

    tokio::time::pause();
    let refill = std::time::Duration::from_millis(20);
    let mut held = Vec::new();
    while held.len() < 64 {
        match subscribe(1) {
            Ok(sub) => held.push(sub),
            Err(refused) => {
                assert!(is_busy::<()>(Err(refused)));
                tokio::time::advance(refill).await;
            }
        }
    }
    tokio::time::advance(std::time::Duration::from_secs(1)).await;
    assert!(is_busy(subscribe(1)), "the cap, with every token spare");
    let other = subscribe(2).expect("another connection has its own cap");
    plugins.ui_unsubscribe(2, other.id);
    plugins.ui_unsubscribe(1, held.pop().unwrap().id);

    let drained = (0..64).any(|_| match subscribe(3) {
        Ok(sub) => {
            plugins.ui_unsubscribe(3, sub.id);
            false
        }
        Err(refused) => is_busy::<()>(Err(refused)),
    });
    assert!(
        drained,
        "a subscribe spends a token even when it is ended at once"
    );
}

#[derive(Clone, Default)]
struct Captured(Arc<std::sync::Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Captured {
    type Writer = Captured;

    fn make_writer(&'a self) -> Captured {
        self.clone()
    }
}

#[tokio::test]
async fn a_ui_call_or_fetch_never_logs_its_arguments_or_its_answer() {
    let home = tempfile::tempdir().unwrap();
    let plugins = install_ui_plugin(home.path()).await;
    let captured = Captured::default();
    let _logging = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(captured.clone())
            .finish(),
    );

    let answer = plugins
        .ui_call(
            "ui",
            "hestia:kernel/messages",
            "text",
            vec![json!("sentinel-key"), json!([["name", "sentinel-value"]])],
        )
        .await
        .unwrap();
    assert_eq!(
        answer,
        json!("sentinel-key"),
        "the key answers when no text does"
    );
    for (interface, function, args) in [
        ("hestia:kernel/secrets", "get", vec![json!("sentinel-key")]),
        ("hestia:servers/server-read", "details", vec![json!(7)]),
        (
            "hestia:servers/server-read",
            "details",
            vec![json!("sentinel-key"), json!("sentinel-extra")],
        ),
    ] {
        let refused = plugins.ui_call("ui", interface, function, args).await;
        assert!(matches!(refused, Err(kernel::UiFailure::Refused(_))));
    }
    let big = json!("x".repeat(300 << 10));
    assert!(plugins
        .ui_call("ui", "hestia:kernel/messages", "text", vec![big, json!([])])
        .await
        .is_err());
    let fetched = plugins
        .ui_fetch(PluginUiFetchParams {
            plugin: "ui".into(),
            method: "POST".into(),
            url: "https://sentinel-host.example/sentinel-path?token=sentinel-token".into(),
            headers: vec![("authorization".into(), "sentinel-header".into())],
            body: "c2VudGluZWwtYm9keQ==".into(),
        })
        .await;
    assert!(matches!(fetched, Err(kernel::UiFailure::Refused(_))));

    let logged = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(logged.contains("UI call"), "something was logged: {logged}");
    assert!(!logged.contains("sentinel"), "{logged}");
}

#[tokio::test]
async fn a_bundle_that_lists_the_outgoing_handler_asks_for_network_connect_with_the_manifests_hosts(
) {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    let mut module: Value = serde_json::from_str(MODULE).unwrap();
    module["packages"]["wasi:http"] = json!("0.2.6");
    module["interfaces"] = json!(["wasi:http/outgoing-handler"]);
    module["topics"] = json!([]);
    let module = module.to_string();
    let mut members = MEMBERS;
    members[0].1 = &module;
    let hosts = "[permissions.\"network:connect\"]\nhosts = [\"cdn.example\"]\n";
    let dir = package(home.path(), &manifest(hosts), &members, None);

    let inspection = plugins.inspect(&dir).await.unwrap();
    let [network] = &inspection.grant.permissions[..] else {
        panic!("one permission, got {:?}", inspection.grant.permissions)
    };
    assert_eq!(network.permission, "network:connect");
    assert_eq!(network.scope.as_ref().unwrap().values, ["cdn.example"]);

    let unscoped = package(home.path(), &manifest(""), &members, None);
    assert!(
        plugins.inspect(&unscoped).await.is_err(),
        "no hosts, no grant"
    );
}

#[tokio::test]
async fn a_frame_page_needs_frame_in_hestia_json_and_only_ui_frame_serves_assets() {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    let module = |frame: bool, interfaces: Value| {
        let mut value: Value = serde_json::from_str(MODULE).unwrap();
        value["frame"] = json!(frame);
        value["interfaces"] = interfaces;
        value.to_string()
    };
    let members = |module: &'static str, page: bool| {
        let mut members = MEMBERS.to_vec();
        members[0].1 = module;
        if page {
            members.push(("assets/page.html", "<p>hello</p>"));
        }
        members
    };
    let framed: &str = module(true, json!([])).leak();
    let unframed: &str = module(false, json!([])).leak();

    for (case, module, page, check) in [
        (
            "a page with no `frame`",
            unframed,
            true,
            (|e: &PackageError| matches!(e, PackageError::Module(ModuleError::FramePage(_))))
                as fn(&PackageError) -> bool,
        ),
        ("`frame` with no page", framed, false, |e| {
            matches!(e, PackageError::Module(ModuleError::FrameUnused))
        }),
    ] {
        let dir = package(home.path(), &manifest(""), &members(module, page), None);
        assert!(check(&refusal(plugins.inspect(&dir).await)), "{case}");
    }
    for name in ["assets/a b.html", "assets/é.png", "assets/a+b.js"] {
        let mut unservable = members(framed, true);
        unservable.push((name, "x"));
        let dir = package(home.path(), &manifest(""), &unservable, None);
        assert!(
            matches!(
                refusal(plugins.inspect(&dir).await),
                PackageError::Bundle(BundleError::Unservable(_))
            ),
            "{name}"
        );
    }

    let dir = package(home.path(), &manifest(""), &members(framed, true), None);
    let inspection = plugins.inspect(&dir).await.unwrap();
    let frame = inspection
        .grant
        .permissions
        .iter()
        .find(|p| p.permission == "ui:frame")
        .expect("`frame` derives ui:frame");
    assert!(frame.scope.is_none() && !frame.optional);
    plugins
        .install(&dir, &inspection.approval_digest, Default::default())
        .await
        .unwrap();
    let bundle = plugins.ui_bundle("ui", None).unwrap();
    assert!(bundle.frame);
    assert_eq!(bundle.pages, ["assets/page.html"]);
    let digest = bundle.digest;
    let asset = |path: &'static str| plugins.ui_frame_asset("ui", &digest, path);
    assert_eq!(
        asset("assets/page.html").await.unwrap(),
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, "<p>hello</p>")
    );
    for path in [
        "ui/index.js",
        "assets/missing.html",
        "assets/../ui/index.js",
    ] {
        assert!(asset(path).await.is_err(), "{path}");
    }
    let wrong = "0".repeat(64);
    let stale = plugins
        .ui_frame_asset("ui", &wrong, "assets/page.html")
        .await;
    assert!(matches!(stale, Err(PluginError::Changed(_))));

    let plain = package(home.path(), &manifest(""), &members(unframed, false), None);
    let held = plugins.inspect(&plain).await.unwrap();
    assert!(held
        .grant
        .permissions
        .iter()
        .all(|p| p.permission != "ui:frame"));
    plugins
        .install(&plain, &held.approval_digest, Default::default())
        .await
        .unwrap();
    let bundle = plugins.ui_bundle("ui", None).unwrap();
    assert!(!bundle.frame && bundle.pages.is_empty());
    let digest = bundle.digest;
    let denied = plugins
        .ui_frame_asset("ui", &digest, "assets/logo.svg")
        .await;
    assert!(
        matches!(denied, Err(PluginError::NoFrame(_))),
        "a plugin without ui:frame has no asset served to a frame: {denied:?}"
    );
}

#[tokio::test]
async fn a_component_less_package_installs_from_its_module_and_runs_no_command() {
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    let dir = package(home.path(), &manifest(""), &MEMBERS, None);

    let inspection = plugins.inspect(&dir).await.unwrap();
    let names: Vec<_> = inspection
        .grant
        .permissions
        .iter()
        .map(|p| p.permission.as_str())
        .collect();
    assert_eq!(names, ["servers:control", "servers:read"]);
    assert_eq!(inspection.grant.requires, ["hestia:servers"]);
    assert!(inspection.grant.contributes.is_empty());

    std::fs::write(dir.join("ui/index.js"), "export default { changed: true }").unwrap();
    let changed = plugins.inspect(&dir).await.unwrap();
    assert_ne!(
        changed.approval_digest, inspection.approval_digest,
        "the approved digest covers the bundle"
    );
    std::fs::write(dir.join("ui/index.js"), MEMBERS[1].1).unwrap();

    let info = plugins
        .install(&dir, &inspection.approval_digest, Default::default())
        .await
        .unwrap();
    assert_eq!(info.state, PluginState::Enabled);
    assert_eq!(info.contributes.pages.len(), 2);
    assert!(!cache_entry("ui").exists(), "nothing was compiled");

    assert_eq!(
        plugins.message("ui", Some("fr"), "greeting").as_deref(),
        Some("Bonjour")
    );
    assert_eq!(
        plugins.message("ui", Some("de"), "greeting").as_deref(),
        Some("Hello")
    );
    assert_eq!(plugins.message("ui", None, "absent"), None);

    let started = plugins.ui_bundle("ui", Some("fr")).unwrap();
    assert_eq!(started.messages.messages["greeting"], "Bonjour");
    assert_eq!(
        plugins.ui_entry("ui", &started.digest).await.unwrap(),
        MEMBERS[1].1,
        "ui/index.js unless the manifest names another"
    );
    assert!(matches!(
        ErrorInfo::from(plugins.ui_bundle("servers", None).unwrap_err()),
        ErrorInfo::UnsupportedOperation {
            reason: Unsupported::PluginHasNoUi
        }
    ));

    let ran = plugins
        .run_command("ui", "any", "{}", Invocation::default())
        .await;
    assert!(matches!(ran, Err(PluginError::NoComponent(_))), "{ran:?}");
    assert!(matches!(
        ErrorInfo::from(ran.unwrap_err()),
        ErrorInfo::UnsupportedOperation {
            reason: Unsupported::PluginHasNoComponent
        }
    ));

    std::fs::write(dir.join("messages/fr.json"), r#"{"greeting":"Salut"}"#).unwrap();
    let revised = plugins.inspect(&dir).await.unwrap();
    let info = plugins
        .install(&dir, &revised.approval_digest, Default::default())
        .await
        .unwrap();
    assert_eq!(info.state, PluginState::Enabled, "an update");
    assert_eq!(
        plugins.message("ui", Some("fr"), "greeting").as_deref(),
        Some("Salut")
    );

    let stored = home.path().join("plugins/ui");
    assert!(stored.join("ui/hestia.json").is_file());
    let again = self::plugins(home.path());
    again.restore().await;
    let listed = again.list().into_iter().find(|p| p.id == "ui").unwrap();
    assert_eq!(
        listed.state,
        PluginState::Enabled,
        "it loads again from disk"
    );

    again.remove("ui").await.unwrap();
    assert!(again.list().iter().all(|p| p.id != "ui"));
    assert!(!stored.exists(), "removed with its bundle");
}

struct Catalogued {
    files: Files,
    plugins: OnceLock<Weak<Plugins>>,
}

impl Services for Catalogued {
    fn data_dir(&self, plugin: &str) -> Option<PathBuf> {
        self.files.data_dir(plugin)
    }

    fn state_dir(&self, plugin: &str) -> Option<PathBuf> {
        self.files.state_dir(plugin)
    }

    fn message(&self, plugin: &str, locale: Option<&str>, key: &str) -> Option<String> {
        self.plugins.get()?.upgrade()?.message(plugin, locale, key)
    }
}

#[tokio::test]
async fn a_scheduled_call_names_no_locale_so_it_reads_the_default_one() {
    let home = tempfile::tempdir().unwrap();
    let services = Arc::new(Catalogued {
        files: Files(home.path().to_owned()),
        plugins: OnceLock::new(),
    });
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Limits::default(),
    )
    .expect("sandbox")
    .with_services(services.clone());
    let plugins = Arc::new(
        Plugins::new(home.path(), Vec::new(), Some(Arc::new(sandbox)))
            .unwrap()
            .with_developer(true),
    );
    services.plugins.set(Arc::downgrade(&plugins)).ok();

    let manifest = "id = \"tick\"\nname = \"tick\"\nversion = \"1.0.0\"\ndefault_locale = \"fr\"\n\
        [[schedules]]\nid = \"nightly\"\nevery = \"1m\"\n";
    let dir = package(
        home.path(),
        manifest,
        &MEMBERS[3..],
        Some(service_guest("tour")),
    );
    let data = kernel::sandbox_root(home.path()).join("tick");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("mode"), "free").unwrap();
    let approved = plugins.inspect(&dir).await.unwrap().approval_digest;
    plugins
        .install(&dir, &approved, Default::default())
        .await
        .unwrap();

    let start = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - 3600;
    plugins.run_due(start).await;
    plugins.run_due(start + 61).await;
    assert_eq!(
        std::fs::read_to_string(data.join("greeted"))
            .unwrap()
            .trim(),
        "Bonjour",
        "the schedule fired, in the plugin's default locale"
    );
}

fn refusal(result: Result<proto::plugin::Inspection, PluginError>) -> PackageError {
    match result {
        Err(PluginError::Package(reason)) => reason,
        other => panic!("expected a package refusal, got {other:?}"),
    }
}

#[tokio::test]
async fn a_bundle_and_a_component_derive_one_grant_and_a_package_is_refused_for_what_it_leaves_out()
{
    let home = tempfile::tempdir().unwrap();
    let plugins = plugins(home.path());
    let hosts = "[permissions.\"network:connect\"]\nhosts = [\"a.example\"]\n";
    let net = || Some(guest("net"));

    let module_with = |change: &dyn Fn(&mut Value)| {
        let mut value: Value = serde_json::from_str(MODULE).unwrap();
        change(&mut value);
        value.to_string()
    };
    let nothing = module_with(&|v| v["contributions"] = json!({}));
    let mixed = package(
        home.path(),
        &format!("id = \"mix\"\nname = \"mix\"\nversion = \"1.0.0\"\n{hosts}"),
        &[
            ("ui/hestia.json", nothing.as_str()),
            ("ui/index.js", "export default {}"),
        ],
        net(),
    );
    let one = plugins.inspect(&mixed).await.unwrap();
    let names: Vec<_> = one
        .grant
        .permissions
        .iter()
        .map(|p| p.permission.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "network:connect",
            "secrets",
            "servers:control",
            "servers:read"
        ]
    );
    assert_eq!(one.grant.requires, ["hestia:servers"]);

    let extra_widget = module_with(&|v| v["contributions"]["widgets"] = json!(["status", "ghost"]));
    let no_widget = module_with(&|v| v["contributions"]["widgets"] = json!([]));
    let no_action = module_with(&|v| v["contributions"]["actions"] = json!([]));
    let command_registered =
        module_with(&|v| v["contributions"]["actions"] = json!(["rescan", "scan"]));
    let with_component_command = format!(
        "{}[[commands]]\nname = \"scan\"\n[[contributes.actions]]\nid = \"scan\"\ntitle = \"Scan\"\ntarget = \"server\"\ncommand = \"scan\"\n",
        manifest(hosts)
    );
    let newer_kernel = module_with(&|v| v["packages"]["hestia:kernel"] = json!("0.1.1"));
    let with_command = format!(
        "{}[[commands]]\nname = \"scan\"\n[[contributes.actions]]\nid = \"scan\"\ntitle = \"Scan\"\ntarget = \"server\"\ncommand = \"scan\"\n",
        manifest("")
    );
    let big = "x".repeat(kernel::BUNDLE_MAX as usize + 1);
    let many: Vec<(String, &str)> = (0..=kernel::BUNDLE_MEMBERS_MAX)
        .map(|n| (format!("assets/{n}.txt"), "x"))
        .collect();
    let many: Vec<(&str, &str)> = many.iter().map(|(n, t)| (n.as_str(), *t)).collect();
    let module = ("ui/hestia.json", MODULE);
    let api = manifest("api = \"0.1.1\"\n");
    let german = manifest("default_locale = \"de\"\n");
    let main_js = manifest("ui_entry = \"ui/main.js\"\n");
    let plain = manifest("");
    let unserved = |e: &PackageError| {
        matches!(
            e,
            PackageError::Manifest(ManifestError::Contribution(
                ContributeError::Unserved { .. }
            ))
        )
    };
    let unlisted = |e: &PackageError| {
        matches!(
            e,
            PackageError::Manifest(ManifestError::Contribution(
                ContributeError::Unlisted { .. }
            ))
        )
    };

    type Check<'a> = &'a dyn Fn(&PackageError) -> bool;
    type Case<'a> = (
        &'a str,
        &'a str,
        Vec<(&'a str, &'a str)>,
        Option<PathBuf>,
        Check<'a>,
    );
    let cases: Vec<Case> = vec![
        ("nothing to run or draw", &plain, vec![], None, &|e| {
            matches!(e, PackageError::Empty)
        }),
        (
            "a declared page no module registers",
            &plain,
            vec![("ui/hestia.json", nothing.as_str())],
            None,
            &unserved,
        ),
        (
            "a registration the manifest lacks",
            &plain,
            vec![("ui/hestia.json", extra_widget.as_str())],
            None,
            &unlisted,
        ),
        (
            "a declared widget no module registers",
            &plain,
            vec![("ui/hestia.json", no_widget.as_str())],
            None,
            &unserved,
        ),
        (
            "a declared handler action no module registers",
            &plain,
            vec![("ui/hestia.json", no_action.as_str())],
            None,
            &unserved,
        ),
        (
            "a command action the module registers as its own",
            &with_component_command,
            vec![("ui/hestia.json", command_registered.as_str())],
            net(),
            &unlisted,
        ),
        (
            "a command action in a package with no component",
            &with_command,
            vec![module],
            None,
            &|e| {
                matches!(
                    e,
                    PackageError::Manifest(ManifestError::Contribution(
                        ContributeError::NoComponent(_)
                    ))
                )
            },
        ),
        (
            "an api the module was not built against",
            &api,
            vec![module],
            None,
            &|e| matches!(e, PackageError::Module(ModuleError::Api { .. })),
        ),
        (
            "a component on another kernel version than the module",
            &plain,
            vec![("ui/hestia.json", newer_kernel.as_str())],
            net(),
            &|e| matches!(e, PackageError::Module(ModuleError::Api { .. })),
        ),
        (
            "an oversize bundle",
            &plain,
            vec![module, ("assets/big.bin", big.as_str())],
            None,
            &|e| matches!(e, PackageError::Bundle(BundleError::TooLarge)),
        ),
        (
            "too many members",
            &plain,
            [vec![module], many].concat(),
            None,
            &|e| matches!(e, PackageError::Bundle(BundleError::TooMany)),
        ),
        (
            "a catalogue without its default locale",
            &german,
            MEMBERS.to_vec(),
            None,
            &|e| {
                matches!(
                    e,
                    PackageError::Bundle(BundleError::Catalogue(CatalogueError::MissingDefault(_)))
                )
            },
        ),
        (
            "a module with no entry script",
            &plain,
            vec![module],
            None,
            &|e| matches!(e, PackageError::UiEntry(entry) if entry == "ui/index.js"),
        ),
        (
            "an entry the manifest names and the bundle lacks",
            &main_js,
            MEMBERS.to_vec(),
            None,
            &|e| matches!(e, PackageError::UiEntry(entry) if entry == "ui/main.js"),
        ),
        (
            "a catalogue named for no locale",
            &plain,
            vec![module, ("messages/Not A Tag.json", "{}")],
            None,
            &|e| matches!(e, PackageError::Bundle(BundleError::Messages(_))),
        ),
    ];
    for (case, text, members, component, expected) in cases {
        let dir = package(home.path(), text, &members, component);
        let reason = refusal(plugins.inspect(&dir).await);
        assert!(expected(&reason), "{case}: {reason}");
    }

    #[cfg(unix)]
    {
        let dir = package(home.path(), &plain, &[module], None);
        std::os::unix::fs::symlink("/etc/hostname", dir.join("ui/linked.js")).unwrap();
        assert!(matches!(
            refusal(plugins.inspect(&dir).await),
            PackageError::Bundle(BundleError::NotAFile(_))
        ));
    }
}
