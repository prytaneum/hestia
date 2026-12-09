//! End-to-end test: spawn the real `hestiad` binary on an isolated socket and
//! data directory, then drive it through the client SDK exactly as a front-end
//! would. This exercises the full stack — transport, router, services, the
//! process supervisor — against a running daemon.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use client::proto::content::{ContentAddItem, ContentAddSpec, ContentKind};
use client::proto::error::{EntryKind, EntryTarget, ErrorInfo};
use client::proto::process::{ProcessSpec, ProcessState};
use client::{Client, ProcessEvent};

/// A spawned daemon that is stopped and reaped on drop.
struct Daemon {
    child: Child,
    home: PathBuf,
    /// Held when this daemon owns its data home, so the directory outlives the
    /// process and is removed with it. A test driving two daemons over one home
    /// keeps the guard itself instead.
    _home: Option<tempfile::TempDir>,
}

impl Daemon {
    fn wait_exit(&mut self) {
        for _ in 0..100 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("daemon did not exit within 5s");
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn temp_home() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("hestia-e2e-")
        .tempdir()
        .expect("temp dir")
}

async fn spawn_daemon() -> (Daemon, Client) {
    let home = temp_home();
    spawn_daemon_at(home.path().to_path_buf(), Some(home)).await
}

async fn spawn_daemon_at(home: PathBuf, guard: Option<tempfile::TempDir>) -> (Daemon, Client) {
    let sock = endpoint(&home);
    let child = Command::new(env!("CARGO_BIN_EXE_hestiad"))
        .arg("serve")
        .env("HESTIA_SOCK", &sock)
        .env("HESTIA_HOME", &home)
        .env("HESTIA_NO_TRAY", "1")
        .env("HESTIA_LOG", "info")
        .spawn()
        .expect("spawn hestiad");

    let mut client = None;
    for _ in 0..100 {
        if let Ok(c) = Client::connect_to(&sock).await {
            if c.app().ping().await.is_ok() {
                client = Some(c);
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let client = client.expect("daemon did not become reachable within 5s");
    (
        Daemon {
            child,
            home,
            _home: guard,
        },
        client,
    )
}

#[cfg(unix)]
fn endpoint(home: &Path) -> PathBuf {
    home.join("hestiad.sock")
}

#[cfg(windows)]
fn endpoint(home: &Path) -> PathBuf {
    let name = home.file_name().expect("a temp dir name").to_string_lossy();
    PathBuf::from(format!(r"\\.\pipe\{name}"))
}

fn shell(posix: &str, cmd: &str) -> ProcessSpec {
    #[cfg(unix)]
    let (program, args) = ("/bin/sh".to_owned(), ["-c", posix]);
    #[cfg(windows)]
    let (program, args) = (
        format!(r"{}\System32\cmd.exe", std::env::var("SystemRoot").unwrap()),
        ["/d", "/c", cmd],
    );
    let _ = (posix, cmd);
    ProcessSpec {
        program,
        args: args.iter().map(|arg| arg.to_string()).collect(),
        ..Default::default()
    }
}

fn repeating(line: &str) -> ProcessSpec {
    shell(
        &format!("while true; do echo {line}; sleep 1; done"),
        &format!("for /l %i in (0,0,1) do @(echo {line}& ping -n 2 127.0.0.1 >nul)"),
    )
}

fn sleeping() -> ProcessSpec {
    shell("sleep 60", "ping -n 61 127.0.0.1 >nul")
}

fn pid_alive(pid: u32) -> bool {
    let pid = sysinfo::Pid::from_u32(pid);
    let mut system = sysinfo::System::new().expect("process table");
    system.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
    system.process(pid).is_some()
}

#[tokio::test]
async fn daemon_serves_the_full_client_surface() {
    let (daemon, client) = spawn_daemon().await;

    let info = client.app().info().await.expect("app.info");
    assert_eq!(info.name, "Hestia");

    let home = client.config().get("home").await.expect("config.get home");
    let home = home
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    assert_eq!(
        std::path::Path::new(&home),
        daemon.home.as_path(),
        "the daemon should report the HESTIA_HOME data directory"
    );

    assert!(client.java().list().await.expect("java.list").is_empty());
    let cache = client.cache().info().await.expect("cache.info");
    assert!(cache.path.starts_with(&daemon.home));

    let mut plugins: Vec<_> = client
        .plugin()
        .list()
        .await
        .expect("plugin.list")
        .into_iter()
        .map(|plugin| plugin.id)
        .collect();
    plugins.sort();
    assert_eq!(plugins, ["content", "instances", "servers"]);
    let unknown = client.plugin().enable("nope").await.unwrap_err();
    assert!(matches!(
        client::error_info(&unknown),
        client::proto::error::ErrorInfo::PluginNotFound { .. }
    ));

    let captured = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = captured.clone();
    let exit = client
        .process()
        .run(
            shell("echo hello; exit 3", "echo hello& exit 3"),
            move |line| sink.lock().unwrap().push(line.line.clone()),
        )
        .await
        .expect("process.run");
    assert_eq!(exit.exit_code, Some(3));
    assert!(!exit.success);
    assert!(
        captured.lock().unwrap().iter().any(|l| l == "hello"),
        "captured output should contain the child's stdout line"
    );

    let started = client
        .process()
        .start(repeating("tick"))
        .await
        .expect("process.start");
    assert!(started.pid > 0);

    tokio::time::sleep(Duration::from_millis(1200)).await;
    let status = client
        .process()
        .status(&started.id)
        .await
        .expect("process.status");
    assert_eq!(status.state, ProcessState::Running);
    let logs = client
        .process()
        .logs(&started.id, None)
        .await
        .expect("process.logs");
    assert!(
        logs.iter().any(|l| l.line == "tick"),
        "buffered logs should hold output"
    );

    client
        .process()
        .stop(&started.id)
        .await
        .expect("process.stop");
    let mut killed = false;
    for _ in 0..40 {
        let s = client
            .process()
            .status(&started.id)
            .await
            .expect("process.status");
        if s.state == ProcessState::Killed {
            killed = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(killed, "the process should report Killed after stop");

    let missing = client
        .files()
        .list("ghost", "")
        .await
        .expect_err("a file listing needs a server");
    assert!(matches!(
        client::error_info(&missing),
        client::proto::error::ErrorInfo::EntryNotFound { .. }
    ));

    client.daemon().stop(false).await.expect("daemon.stop");
    drop(daemon);
}

#[tokio::test]
async fn supervised_processes_survive_a_daemon_restart() {
    let home = temp_home();
    let path = home.path().to_path_buf();
    let (mut daemon, client) = spawn_daemon_at(path.clone(), None).await;

    let started = client
        .process()
        .start(ProcessSpec {
            id: "e2e-survivor".into(),
            ..sleeping()
        })
        .await
        .expect("process.start");
    let pid = started.pid;
    assert!(pid_alive(pid));

    client.daemon().stop(false).await.expect("daemon.stop");
    drop(client);
    daemon.wait_exit();
    assert!(
        pid_alive(pid),
        "the process should outlive the daemon that spawned it"
    );

    let (daemon2, client) = spawn_daemon_at(path, None).await;
    let status = client
        .process()
        .status("e2e-survivor")
        .await
        .expect("process.status after restart");
    assert_eq!(status.state, ProcessState::Running);
    assert_eq!(status.pid, pid, "the adopted process keeps its pid");

    client
        .process()
        .stop("e2e-survivor")
        .await
        .expect("process.stop");
    let mut stopped = false;
    for _ in 0..100 {
        let s = client.process().status("e2e-survivor").await.unwrap();
        if s.state == ProcessState::Killed {
            stopped = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(stopped, "an adopted process should still be stoppable");
    assert!(!pid_alive(pid));

    drop(daemon2);
    drop(daemon);
}

#[tokio::test]
async fn following_a_key_survives_a_stop_and_start() {
    let (daemon, client) = spawn_daemon().await;
    let entry = "follow-e2e".to_string();

    let spec = |marker: &str| ProcessSpec {
        id: entry.clone(),
        ..repeating(marker)
    };

    client
        .process()
        .start(spec("first"))
        .await
        .expect("process.start");

    let mut events = client
        .process()
        .subscribe(&entry)
        .await
        .expect("process.subscribe");

    wait_for(
        &mut events,
        |e| matches!(e, ProcessEvent::Output(l) if l.line == "first"),
    )
    .await;

    client.process().stop(&entry).await.expect("process.stop");
    wait_for(&mut events, |e| matches!(e, ProcessEvent::Exit(_))).await;

    client
        .process()
        .start(spec("second"))
        .await
        .expect("process.start after stop");
    wait_for(&mut events, |e| matches!(e, ProcessEvent::Started(_))).await;
    wait_for(
        &mut events,
        |e| matches!(e, ProcessEvent::Output(l) if l.line == "second"),
    )
    .await;

    client.process().stop(&entry).await.expect("process.stop");
    client.daemon().stop(true).await.expect("daemon.stop");
    drop(daemon);
}

/// Pull events until one satisfies `wanted`, failing the test on a timeout —
/// a stream that ended is exactly the defect under test.
async fn wait_for(
    events: &mut tokio::sync::mpsc::UnboundedReceiver<ProcessEvent>,
    wanted: impl Fn(&ProcessEvent) -> bool,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while let Ok(Some(event)) = tokio::time::timeout_at(deadline, events.recv()).await {
        if wanted(&event) {
            return;
        }
    }
    panic!("the event stream ended or timed out before the expected event");
}

#[tokio::test]
async fn daemon_stop_all_takes_workloads_down() {
    let (mut daemon, client) = spawn_daemon().await;

    let started = client
        .process()
        .start(sleeping())
        .await
        .expect("process.start");

    client.daemon().stop(true).await.expect("daemon.stop");
    drop(client);
    daemon.wait_exit();
    for _ in 0..50 {
        if !pid_alive(started.pid) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("stop --all should take the workload down with the daemon");
}

/// A client that did not make the call hears of it on `changed`, and a read says
/// nothing.
#[tokio::test]
async fn a_successful_mutation_publishes_what_it_changed() {
    let (daemon, client) = spawn_daemon().await;
    let mut events = client.session().listen(None);
    client
        .session()
        .call::<client::proto::events::EventsSubscribe>(&Default::default())
        .await
        .expect("events.subscribe");

    client
        .config()
        .get("defaults.jvm-args")
        .await
        .expect("config.get");
    client
        .config()
        .set("defaults.jvm-args", serde_json::json!("-Xmx1G"))
        .await
        .expect("config.set");

    let event = tokio::time::timeout(Duration::from_secs(10), events.recv())
        .await
        .expect("an event within the timeout")
        .expect("the stream is open");
    assert_eq!(event.topic, "changed");
    assert_eq!(
        event.payload,
        serde_json::json!({ "scope": "config", "ids": [] })
    );

    client.daemon().stop(true).await.expect("daemon.stop");
    drop(daemon);
}

fn sodium_spec() -> ContentAddSpec {
    ContentAddSpec {
        kind: ContentKind::Mod,
        items: vec![ContentAddItem {
            project: "sodium".into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[tokio::test]
async fn an_instance_target_is_gated_on_an_account_but_a_server_target_is_not() {
    let (_daemon, client) = spawn_daemon().await;
    let instance = EntryTarget::new(EntryKind::Instance, "nothing-here");
    let server = EntryTarget::new(EntryKind::Server, "nothing-here");

    let refused = client
        .content()
        .add(&instance, sodium_spec(), |_| {})
        .await
        .expect_err("content.add on an instance without an account");
    assert!(
        matches!(client::error_info(&refused), ErrorInfo::SignInRequired),
        "an instance target signed out must say to sign in, got {refused}"
    );

    let refused = client
        .modpack()
        .status(&instance)
        .await
        .expect_err("modpack.status on an instance without an account");
    assert!(matches!(
        client::error_info(&refused),
        ErrorInfo::SignInRequired
    ));

    let missing = client
        .content()
        .add(&server, sodium_spec(), |_| {})
        .await
        .expect_err("content.add on a server that does not exist");
    assert!(
        matches!(
            client::error_info(&missing),
            ErrorInfo::EntryNotFound {
                entry: EntryKind::Server,
                ..
            }
        ),
        "a server target is never refused for lack of an account, got {missing}"
    );

    let missing = client
        .modpack()
        .status(&server)
        .await
        .expect_err("modpack.status on a server that does not exist");
    assert!(matches!(
        client::error_info(&missing),
        ErrorInfo::EntryNotFound { .. }
    ));
}

const OWNED: &[(&str, &[&str])] = &[
    ("server.list", &["servers"]),
    ("server.stop", &["servers"]),
    ("server.files.list", &["servers"]),
    ("server.backup.list", &["servers"]),
    ("server.task.list", &["servers"]),
    ("instance.list", &["instances"]),
    ("instance.stop", &["instances"]),
    ("instance.export.formats", &["instances"]),
    ("sync.get", &["instances"]),
    ("screenshot.list", &["instances"]),
    ("content.sources", &["content"]),
    ("server.content.list", &["content", "servers"]),
    ("instance.content.list", &["content", "instances"]),
    ("server.modpack.status", &["content", "servers"]),
    ("instance.modpack.status", &["content", "instances"]),
];

async fn refused_for(client: &Client, channel: &str) -> Option<String> {
    let target = serde_json::json!({ "target": { "entry": "nothing-here" } });
    let response = client
        .session()
        .call_raw(channel, target, Duration::from_secs(10))
        .await
        .expect(channel);
    let error = response.error?;
    (error["kind"] == "plugin_disabled").then(|| error["plugin"].as_str().unwrap().to_string())
}

async fn works(client: &Client, plugin: &str) {
    let answered = match plugin {
        "servers" => client.server().list().await.map(drop),
        "instances" => client.instance().list().await.map(drop),
        _ => client.content().sources().await.map(drop),
    };
    answered.unwrap_or_else(|e| panic!("{plugin} stopped working: {e}"));
}

#[tokio::test]
async fn a_disabled_built_in_closes_its_channels_and_only_those() {
    let home = temp_home();
    std::fs::write(
        home.path().join("accounts.json"),
        serde_json::json!({
            "accounts": [{
                "uuid": "00000000000000000000000000000001",
                "name": "player",
                "refreshToken": "r",
                "accessToken": "a",
                "expiresAt": i64::MAX,
                "needsReauth": false,
            }],
            "defaultUuid": "00000000000000000000000000000001",
        })
        .to_string(),
    )
    .unwrap();
    // An update check holds the three plugins while it runs, and the daemon starts one at launch
    // and again when the network comes up; offline mode keeps both from starting.
    std::fs::write(
        home.path().join("config.json"),
        serde_json::json!({ "network": { "offline": true } }).to_string(),
    )
    .unwrap();
    let (_daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    for disabled in ["servers", "instances", "content"] {
        client
            .plugin()
            .disable(disabled, false)
            .await
            .expect(disabled);
        for other in ["servers", "instances", "content"] {
            if other != disabled {
                works(&client, other).await;
            }
        }
        for (channel, owners) in OWNED {
            let expected = owners.contains(&disabled).then(|| disabled.to_string());
            assert_eq!(
                refused_for(&client, channel).await,
                expected,
                "{channel} with {disabled} disabled"
            );
        }
        client.plugin().enable(disabled).await.expect(disabled);
        for (channel, _) in OWNED {
            assert_eq!(
                refused_for(&client, channel).await,
                None,
                "{channel} after enabling {disabled}"
            );
        }
    }
}

#[path = "../../kernel/tests/fixture/png.rs"]
mod png;
#[path = "../../kernel/tests/fixture/servers.rs"]
mod servers;
#[path = "../../kernel/tests/fixture/service.rs"]
mod service;
#[path = "../../kernel/tests/fixture/workspace.rs"]
mod workspace;
use servers::{SERVERS_COMMANDS, SERVERS_MANIFEST};
use service::service_guest;

#[path = "../../kernel/tests/fixture/repository.rs"]
mod publisher;
use publisher::{sign, Publisher};

use base64::Engine as _;

fn run_of(id: &str, plugin: &str, command: &str) -> client::proto::plugin::PluginRunParams {
    client::proto::plugin::PluginRunParams {
        id: id.into(),
        plugin: plugin.into(),
        command: command.into(),
        args: "{}".into(),
        locale: None,
    }
}

async fn set_developer(client: &Client, on: bool) {
    client
        .config()
        .set("plugins.developer", serde_json::json!(on))
        .await
        .expect("config.set");
}

#[tokio::test]
async fn a_plugin_installed_from_a_directory_runs_only_while_developer_mode_is_on() {
    use client::proto::plugin::PluginState;

    let (daemon, client) = spawn_daemon().await;
    let package = daemon.home.join("pkg");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("plugin.toml"),
        "id = \"dev-demo\"\nname = \"Dev demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(package.join("plugin.wasm"), b"\0asm\x0d\0\x01\0").unwrap();
    let path = package.to_string_lossy().into_owned();
    let state = || async {
        let listed = client.plugin().list().await.expect("plugin.list");
        listed.iter().find(|p| p.id == "dev-demo").map(|p| p.state)
    };

    let digest = client
        .plugin()
        .inspect(&path)
        .await
        .unwrap()
        .approval_digest;
    let refused = client
        .plugin()
        .install(&path, &digest, Default::default())
        .await
        .unwrap_err();
    assert_eq!(
        client::error_info(&refused),
        ErrorInfo::PluginDeveloperMode,
        "refused while it is off"
    );

    set_developer(&client, true).await;
    let installed = client
        .plugin()
        .install(&path, &digest, Default::default())
        .await
        .unwrap();
    assert_eq!(installed.state, PluginState::Enabled);

    set_developer(&client, false).await;
    assert_eq!(state().await, Some(PluginState::Failed));
    let enable = client.plugin().enable("dev-demo").await.unwrap_err();
    assert_eq!(client::error_info(&enable), ErrorInfo::PluginDeveloperMode);

    set_developer(&client, true).await;
    assert_eq!(state().await, Some(PluginState::Enabled));
}

async fn install_tour(daemon: &Daemon, client: &Client, id: &str, commands: &[&str]) -> PathBuf {
    install_tour_with(daemon, client, id, commands, "", &[]).await
}

async fn install_tour_with(
    daemon: &Daemon,
    client: &Client,
    id: &str,
    commands: &[&str],
    extra: &str,
    members: &[(&str, &str)],
) -> PathBuf {
    let package = daemon.home.join(format!("pkg-{id}"));
    std::fs::create_dir_all(&package).unwrap();
    let declared: String = commands
        .iter()
        .map(|name| format!("[[commands]]\nname = \"{name}\"\n"))
        .collect();
    std::fs::write(
        package.join("plugin.toml"),
        format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{extra}{declared}"),
    )
    .unwrap();
    for (name, text) in members {
        let path = package.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::copy(service_guest("tour"), package.join("plugin.wasm")).unwrap();
    let data = kernel::sandbox_root(&daemon.home).join(id);
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("mode"), "free").unwrap();
    let path = package.to_string_lossy().into_owned();
    let inspection = client.plugin().inspect(&path).await.expect("inspect");
    client
        .plugin()
        .install(&path, &inspection.approval_digest, Default::default())
        .await
        .expect("install");
    data
}

#[tokio::test]
async fn a_plugins_text_comes_from_its_catalogue_in_the_locale_plugin_run_sent() {
    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    let data = install_tour_with(
        &daemon,
        &client,
        "tour",
        &["say"],
        "default_locale = \"en\"\n",
        &[
            (
                "messages/en.json",
                r#"{"greeting":"Hello","only-default":"Only"}"#,
            ),
            ("messages/fr.json", r#"{"greeting":"Bonjour"}"#),
            ("messages/de.json", r#"{"greeting":"Hallo"}"#),
        ],
    )
    .await;

    for (n, locale) in [Some("fr"), Some("de-DE"), Some("es"), None]
        .into_iter()
        .enumerate()
    {
        let mut params = run_of(&format!("e2e-say-{n}"), "tour", "say");
        params.locale = locale.map(str::to_owned);
        client
            .plugin()
            .run(&params, |_| {}, |_| {})
            .await
            .expect("say");
    }
    let said = std::fs::read_to_string(data.join("said")).unwrap();
    assert_eq!(
        said.lines().collect::<Vec<_>>(),
        [
            "Bonjour|Only|absent",
            "Hallo|Only|absent",
            "Hello|Only|absent",
            "Hello|Only|absent"
        ],
        "the locale, then its language (de-DE finds de), then the default locale, then the key"
    );

    let mut malformed = run_of("e2e-say-bad", "tour", "say");
    malformed.locale = Some("not a locale".into());
    let refused = client
        .plugin()
        .run(&malformed, |_| {}, |_| {})
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&refused),
            ErrorInfo::MalformedRequest { .. }
        ),
        "{refused}"
    );

    for (case, files) in [
        (
            "a catalogue without the default locale",
            vec![("messages/fr.json", "{}")],
        ),
        (
            "a catalogue file that is not a locale",
            vec![
                ("messages/en.json", "{}"),
                ("messages/not a tag.json", "{}"),
            ],
        ),
    ] {
        let package = daemon.home.join("pkg-catalogue");
        let _ = std::fs::remove_dir_all(&package);
        std::fs::create_dir_all(package.join("messages")).unwrap();
        std::fs::write(
            package.join("plugin.toml"),
            "id = \"cat\"\nname = \"cat\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        std::fs::copy(service_guest("tour"), package.join("plugin.wasm")).unwrap();
        for (name, text) in files {
            std::fs::write(package.join(name), text).unwrap();
        }
        let refused = client
            .plugin()
            .inspect(&package.to_string_lossy())
            .await
            .unwrap_err();
        assert!(
            matches!(
                client::error_info(&refused),
                ErrorInfo::PluginInvalid { .. }
            ),
            "{case}: {refused}"
        );
    }
}

#[tokio::test]
async fn a_frame_starts_only_from_a_package_that_still_matches_its_approval() {
    use client::proto::plugin::{
        PluginUiAsset, PluginUiAssetParams, PluginUiBundle, PluginUiBundleParams, PluginUiFrame,
        PluginUiFrameParams,
    };

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    install_tour_with(
        &daemon,
        &client,
        "tour",
        &[],
        "default_locale = \"en\"\nui_entry = \"ui/main.js\"\n",
        &[
            (
                "ui/hestia.json",
                r#"{"schemaVersion":1,"ui":"0.1.0","packages":{"hestia:kernel":"0.1.0"},"frame":true}"#,
            ),
            ("ui/main.js", "start();"),
            ("assets/page.html", "<p>hi</p>"),
            ("messages/en.json", r#"{"greeting":"Hello","only":"Only"}"#),
            ("messages/fr.json", r#"{"greeting":"Bonjour"}"#),
        ],
    )
    .await;
    let session = client.session();
    let bundle = |locale: &'static str| async move {
        session
            .call::<PluginUiBundle>(&PluginUiBundleParams {
                plugin: "tour".into(),
                locale: Some(locale.into()),
            })
            .await
    };
    let frame = |digest: String| async move {
        session
            .call::<PluginUiFrame>(&PluginUiFrameParams {
                plugin: "tour".into(),
                digest,
            })
            .await
    };

    let started = bundle("fr-CA").await.expect("bundle");
    assert_eq!(started.messages.locale, "fr", "fr-CA finds fr");
    assert_eq!(started.messages.messages["greeting"], "Bonjour");
    assert_eq!(started.fallback.locale, "en");
    assert_eq!(started.fallback.messages["only"], "Only");
    assert!(started.frame);
    assert_eq!(started.pages, ["assets/page.html"]);
    assert_eq!(
        frame(started.digest.clone()).await.expect("frame").entry,
        "start();"
    );

    let wrong = frame("0".repeat(64)).await.unwrap_err();
    assert!(
        matches!(client::error_info(&wrong), ErrorInfo::PluginChanged { .. }),
        "a digest the package no longer has: {wrong}"
    );

    let asset = |digest: String, path: &'static str| async move {
        session
            .call::<PluginUiAsset>(&PluginUiAssetParams {
                plugin: "tour".into(),
                digest,
                path: path.into(),
            })
            .await
    };
    assert_eq!(
        asset(started.digest.clone(), "assets/page.html")
            .await
            .expect("a page of a plugin holding ui:frame")
            .body,
        base64::engine::general_purpose::STANDARD.encode("<p>hi</p>")
    );
    let outside = asset(started.digest.clone(), "ui/main.js")
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&outside),
            ErrorInfo::MalformedRequest { .. }
        ),
        "only assets/ is served to a page: {outside}"
    );
    let stale = asset("0".repeat(64), "assets/page.html").await.unwrap_err();
    assert!(
        matches!(client::error_info(&stale), ErrorInfo::PluginChanged { .. }),
        "an asset at a digest the package no longer has: {stale}"
    );

    install_tour_with(
        &daemon,
        &client,
        "plain",
        &[],
        "default_locale = \"en\"\nui_entry = \"ui/main.js\"\n",
        &[
            (
                "ui/hestia.json",
                r#"{"schemaVersion":1,"ui":"0.1.0","packages":{"hestia:kernel":"0.1.0"}}"#,
            ),
            ("ui/main.js", "start();"),
            ("messages/en.json", r#"{"greeting":"Hello"}"#),
        ],
    )
    .await;
    let plain = session
        .call::<PluginUiBundle>(&PluginUiBundleParams {
            plugin: "plain".into(),
            locale: None,
        })
        .await
        .expect("plain bundle");
    assert!(!plain.frame && plain.pages.is_empty());
    let denied = session
        .call::<PluginUiAsset>(&PluginUiAssetParams {
            plugin: "plain".into(),
            digest: plain.digest,
            path: "assets/page.html".into(),
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&denied),
            ErrorInfo::UnsupportedOperation {
                reason: client::proto::error::Unsupported::PluginHasNoFrame
            }
        ),
        "a plugin without ui:frame is served no asset: {denied}"
    );

    let badly_tagged = bundle("not a locale").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&badly_tagged),
            ErrorInfo::MalformedRequest { .. }
        ),
        "{badly_tagged}"
    );

    let entry = daemon.home.join("plugins/tour/ui/main.js");
    std::fs::write(&entry, "steal();").unwrap();
    let altered = frame(started.digest.clone()).await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&altered),
            ErrorInfo::PluginChanged { .. }
        ),
        "a package altered at rest: {altered}"
    );

    std::fs::write(&entry, "start();").unwrap();
    client.plugin().disable("tour", false).await.unwrap();
    let off = bundle("en").await.unwrap_err();
    assert!(
        matches!(client::error_info(&off), ErrorInfo::PluginDisabled { .. }),
        "{off}"
    );
}

#[tokio::test]
async fn a_plugin_command_runs_as_a_job_asks_its_starter_and_starts_jobs_of_its_own() {
    use client::proto::plugin::PluginQuestion;

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    let data = install_tour(&daemon, &client, "tour", &["echo", "ask", "spawn", "wait"]).await;
    let other = install_tour(&daemon, &client, "other", &["spawn"]).await;

    let refused = client
        .plugin()
        .run(&run_of("e2e-nope", "tour", "nope"), |_| {}, |_| {})
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&refused),
            ErrorInfo::PluginInvalid { .. }
        ),
        "an undeclared command starts no job: {refused}"
    );

    let (seen, mut drawn) = tokio::sync::mpsc::unbounded_channel();
    let plugin = client.plugin();
    let ask = run_of("e2e-ask", "tour", "ask");
    let asking = plugin.run(
        &ask,
        |_| {},
        move |event| {
            let _ = seen.send(event.clone());
        },
    );
    let answering = async {
        while let Some(event) = drawn.recv().await {
            if event.topic == "plugin.question" {
                let question: PluginQuestion = serde_json::from_value(event.payload).unwrap();
                assert_eq!(question.id.as_deref(), Some("e2e-ask"));
                client
                    .plugin()
                    .answer(&question.request, &question.plugin, true)
                    .await
                    .unwrap();
                return;
            }
        }
    };
    let (asked, ()) = tokio::join!(asking, answering);
    asked.expect("the command finishes once its starter answers");
    let ran = std::fs::read_to_string(data.join("ran")).unwrap();
    assert!(ran.contains("confirmed"), "{ran}");

    let mut events = client.session().listen_drawing_plugins().await.unwrap();
    client
        .plugin()
        .run(&run_of("e2e-spawn", "tour", "spawn"), |_| {}, |_| {})
        .await
        .expect("spawn");
    let child = std::fs::read_to_string(data.join("spawned")).unwrap();
    let child = child.trim();
    assert!(child.starts_with("plugin-tour-"), "{child}");
    loop {
        let event = events.recv().await.expect("daemon events");
        if event.topic == "plugin.notice" && event.payload["message"] == "job ended" {
            break;
        }
    }
    let done = std::fs::read_to_string(data.join("done")).unwrap();
    assert_eq!(done.trim(), format!("{child} Outcome::Succeeded"));

    let started = client
        .plugin()
        .run(&run_of("e2e-other", "other", "spawn"), |_| {}, |_| {})
        .await
        .unwrap_err();
    assert!(
        matches!(client::error_info(&started), ErrorInfo::PluginFailed { plugin, .. } if plugin == "other"),
        "a plugin starts only commands it declared itself: {started}"
    );
    assert!(!other.join("spawned").exists());

    let mut waiting = client.session().listen_drawing_plugins().await.unwrap();
    let plugin = client.plugin();
    let wait = run_of("e2e-wait", "tour", "wait");
    let running = plugin.run(&wait, |_| {}, |_| {});
    let interrupting = async {
        loop {
            let event = waiting.recv().await.expect("daemon events");
            if event.topic == "plugin.notice" && event.payload["message"] == "waiting" {
                break;
            }
        }
        let disable = client.plugin().disable("tour", false).await.unwrap_err();
        assert_eq!(
            client::error_info(&disable),
            ErrorInfo::PluginBusy {
                plugin: "tour".into()
            },
            "a running command keeps its plugin"
        );
        set_developer(&client, false).await;
    };
    let (stopped, ()) = tokio::join!(running, interrupting);
    let stopped = stopped.unwrap_err();
    assert!(
        matches!(client::error_info(&stopped), ErrorInfo::PluginFailed { plugin, .. } if plugin == "tour"),
        "developer mode off stops what it was running: {stopped}"
    );
}

#[tokio::test]
async fn an_instance_change_is_heard_for_an_edit_and_a_job_and_never_for_an_export_or_a_removed_one(
) {
    use client::proto::plugin::{Choice, EntryScope};
    use client::proto::profile::InstanceProfile;
    use client::proto::transfer::ExportFormat;

    let home = temp_home();
    let (ex, other) = {
        let engine = engine::Engine::new(Some(home.path()));
        let create = |name| {
            engine
                .instances()
                .create(
                    name,
                    InstanceProfile {
                        flavor: "vanilla".into(),
                        game_version: "1.21".into(),
                        ..InstanceProfile::default()
                    },
                )
                .unwrap()
                .id
        };
        (create("ex"), create("other"))
    };
    let uuid = "00000000000000000000000000000001";
    std::fs::write(
        home.path().join("accounts.json"),
        serde_json::json!({
            "accounts": [{
                "uuid": uuid,
                "name": "player",
                "refreshToken": "fixture-refresh",
                "accessToken": "fixture-access",
                "expiresAt": common::now_unix() + 86_400,
                "needsReauth": false,
            }],
            "defaultUuid": uuid,
        })
        .to_string(),
    )
    .unwrap();
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;

    let package = daemon.home.join("pkg-ann");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("plugin.toml"),
        "id = \"ann\"\nname = \"ann\"\nversion = \"0.1.0\"\n[permissions.\"instances:patch\"]\njvm = [\"-Xmx\"]\n",
    )
    .unwrap();
    std::fs::copy(service_guest("launch"), package.join("plugin.wasm")).unwrap();
    let path = package.to_string_lossy().into_owned();
    let inspection = client.plugin().inspect(&path).await.expect("inspect");
    let everything = Choice {
        entries: EntryScope {
            all: true,
            ids: Vec::new(),
        },
        ..Choice::default()
    };
    client
        .plugin()
        .install(&path, &inspection.approval_digest, everything)
        .await
        .expect("install");
    let noted = kernel::sandbox_root(&daemon.home)
        .join("ann")
        .join("changed");
    let instance = |id: &str| EntryTarget::new(EntryKind::Instance, id);
    let mut notices_rx = client.session().listen_drawing_plugins().await.unwrap();

    client
        .entry()
        .rename(&instance(&ex), "ex renamed")
        .await
        .unwrap();
    let out = daemon.home.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let exported = client
        .transfer()
        .export(
            &other,
            ExportFormat::Hestia,
            out.to_str().unwrap(),
            Vec::new(),
            |_| {},
        )
        .await
        .unwrap();
    let imported = client
        .transfer()
        .import(&exported.path, "imported", |_| {})
        .await
        .unwrap()
        .instance
        .id;
    client.entry().remove(&instance(&ex)).await.unwrap();
    client
        .entry()
        .rename(&instance(&other), "other renamed")
        .await
        .unwrap();

    let mut notices = Vec::new();
    while notices.len() < 3 {
        let event = tokio::time::timeout(Duration::from_secs(10), notices_rx.recv())
            .await
            .expect("the plugin heard the changes in time")
            .expect("daemon events");
        if event.topic == "plugin.notice" {
            notices.push(event.payload["message"].as_str().unwrap().to_owned());
        }
    }
    let expected = [ex, imported, other];
    assert_eq!(
        notices,
        expected.clone().map(|id| format!("noted:{id}")),
        "an edit and an import are heard; an export and a removal are not"
    );
    let noted = std::fs::read_to_string(&noted).unwrap();
    assert_eq!(noted.lines().collect::<Vec<_>>(), expected);
}

fn write_server(home: &Path, id: &str, port: u16) {
    write_server_of(home, id, port, "vanilla");
}

fn write_server_of(home: &Path, id: &str, port: u16, flavor: &str) {
    let dir = home.join("servers").join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("server.json"),
        serde_json::json!({
            "id": id,
            "name": id,
            "createdUnix": 1,
            "gamePort": port,
            "phase": "ready",
            "profile": {
                "flavor": flavor,
                "gameVersion": "1.21",
                "runtime": {
                    "type": "java",
                    "jar": { "built": { "filename": "server.jar" } },
                    "launch": "jar",
                    "javaMajor": 21,
                    "jvmArgs": [],
                },
            },
        })
        .to_string(),
    )
    .unwrap();
}

#[cfg(unix)]
fn write_fake_java(home: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let bin = home.join("java/fixture-21/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let java = bin.join("java");
    std::fs::write(
        &java,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > argv.tmp && mv argv.tmp argv.txt\nexec sleep 300\n",
    )
    .unwrap();
    std::fs::set_permissions(&java, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(
        bin.parent().unwrap().join("runtime.json"),
        serde_json::json!({
            "vendor": "fixture",
            "major": 21,
            "release_name": "jdk-21",
            "executable": "bin/java",
        })
        .to_string(),
    )
    .unwrap();
}

#[cfg(unix)]
async fn argv_of(file: PathBuf) -> Vec<String> {
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match std::fs::read_to_string(&file) {
                Ok(text) => break text.lines().map(str::to_owned).collect(),
                Err(_) => tokio::task::yield_now().await,
            }
        }
    })
    .await
    .expect("the server's java wrote its arguments")
}

async fn install_watcher(daemon: &Daemon, client: &Client, servers: &[&str]) -> PathBuf {
    install_watcher_with_icon(daemon, client, servers, None).await
}

async fn install_watcher_with_icon(
    daemon: &Daemon,
    client: &Client,
    servers: &[&str],
    icon: Option<&[u8]>,
) -> PathBuf {
    use client::proto::plugin::{Choice, EntryScope};

    let package = daemon.home.join("pkg-watcher");
    std::fs::create_dir_all(&package).unwrap();
    let commands: String = SERVERS_COMMANDS
        .iter()
        .chain(&["update"])
        .map(|name| format!("[[commands]]\nname = \"{name}\"\n"))
        .collect();
    let icon_key = match icon {
        Some(bytes) => {
            std::fs::write(package.join("icon.png"), bytes).unwrap();
            "icon = \"icon.png\"\n"
        }
        None => "",
    };
    std::fs::write(
        package.join("plugin.toml"),
        format!(
            "id = \"watcher\"\nname = \"watcher\"\nversion = \"0.1.0\"\n{icon_key}{}[permissions.\"servers:manage\"]\n{commands}",
            SERVERS_MANIFEST
        ),
    )
    .unwrap();
    std::fs::copy(service_guest("servers"), package.join("plugin.wasm")).unwrap();
    let path = package.to_string_lossy().into_owned();
    let inspection = client.plugin().inspect(&path).await.expect("inspect");
    let scoped = Choice {
        entries: EntryScope {
            all: false,
            ids: servers.iter().map(|id| id.to_string()).collect(),
        },
        ..Choice::default()
    };
    client
        .plugin()
        .install(&path, &inspection.approval_digest, scoped)
        .await
        .expect("install");
    kernel::sandbox_root(&daemon.home).join("watcher")
}

#[tokio::test]
async fn a_plugin_reaches_and_hears_only_the_servers_in_its_entries_scope() {
    let home = temp_home();
    write_server(home.path(), "alpha", 41001);
    write_server(home.path(), "beta", 41002);
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    let data = install_watcher(&daemon, &client, &["alpha"]).await;
    std::fs::create_dir_all(&data).unwrap();
    for (server, answer) in [("beta", "denied servers:read"), ("alpha", "ok")] {
        std::fs::write(data.join("target"), server).unwrap();
        client
            .plugin()
            .run(&run_of("e2e-status", "watcher", "status"), |_| {}, |_| {})
            .await
            .expect("status");
        assert_eq!(
            std::fs::read_to_string(data.join("status")).unwrap(),
            answer,
            "a typed call as the plugin on {server}"
        );
    }

    let mut notices = client.session().listen_drawing_plugins().await.unwrap();
    for server in ["beta", "alpha"] {
        client
            .entry()
            .config_set(&EntryTarget::new(EntryKind::Server, server), "memory", "1G")
            .await
            .expect("config.set");
    }
    let heard = loop {
        let event = tokio::time::timeout(Duration::from_secs(10), notices.recv())
            .await
            .expect("the plugin heard the change in time")
            .expect("daemon events");
        if event.topic == "plugin.notice" {
            break event.payload["message"].as_str().unwrap().to_owned();
        }
    };
    assert_eq!(
        heard, "noted:changed alpha",
        "an event about a server outside the scope is not delivered, one inside it is"
    );
}

fn amend_approval(daemon: &Daemon, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = daemon.home.join("plugins/watcher/approval.json");
    let mut approval = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    edit(&mut approval);
    std::fs::write(&path, serde_json::to_vec(&approval).unwrap()).unwrap();
}

#[tokio::test]
async fn the_grant_read_serves_the_live_link_and_falls_back_to_the_record() {
    let home = temp_home();
    let path = home.path().to_path_buf();
    write_server(&path, "alpha", 41001);
    let (mut daemon, client) = spawn_daemon_at(path.clone(), None).await;
    set_developer(&client, true).await;
    install_watcher(&daemon, &client, &["alpha"]).await;

    let approved = client
        .plugin()
        .grant("watcher")
        .await
        .expect("plugin.grant");
    let optional: Vec<_> = approved
        .grant
        .permissions
        .iter()
        .filter(|held| held.optional)
        .map(|held| held.permission.as_str())
        .collect();
    assert_eq!(optional, ["servers:console", "servers:restore"]);
    assert!(approved.signer.is_none(), "a directory install is unsigned");
    assert!(approved.granted.iter().any(|name| name == "servers:files"));
    assert!(!approved
        .granted
        .iter()
        .any(|name| name == "servers:console"));

    client
        .plugin()
        .set_permission("watcher", "servers:console", true)
        .await
        .expect("grant the optional permission");
    let after = client
        .plugin()
        .grant("watcher")
        .await
        .expect("plugin.grant");
    assert_eq!(after.grant, approved.grant, "the approval itself is fixed");
    assert!(after.granted.iter().any(|name| name == "servers:console"));

    amend_approval(&daemon, |approval| {
        for held in approval["grant"]["permissions"].as_array_mut().unwrap() {
            held["prompt"] = "recorded".into();
        }
    });
    let live = client.plugin().grant("watcher").await.unwrap();
    assert_eq!(
        live.grant, after.grant,
        "a loaded plugin answers from its link, not the record"
    );

    client.daemon().stop(false).await.expect("daemon.stop");
    drop(client);
    daemon.wait_exit();
    amend_approval(&daemon, |approval| approval["digest"] = "changed".into());
    let (_restarted, client) = spawn_daemon_at(path, None).await;
    let recorded = client.plugin().grant("watcher").await.unwrap();
    assert!(recorded
        .grant
        .permissions
        .iter()
        .all(|held| held.prompt == "recorded"));
    assert!(
        recorded
            .granted
            .iter()
            .any(|name| name == "servers:console"),
        "the fallback honours the saved choice"
    );

    let builtin = client.plugin().grant("servers").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&builtin),
            ErrorInfo::PluginBuiltin { .. }
        ),
        "a built-in holds no grant: {builtin}"
    );
}

#[tokio::test]
async fn a_plugins_icon_and_readme_are_served_from_its_package_or_built_in_with_the_network_off() {
    use client::proto::plugin::PluginKind;

    let home = temp_home();
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    client
        .config()
        .set("network.offline", serde_json::json!(true))
        .await
        .expect("config.set");

    install_watcher(&daemon, &client, &[]).await;
    let bare = client.plugin().list().await.unwrap();
    let watcher = bare.iter().find(|plugin| plugin.id == "watcher").unwrap();
    assert!(!watcher.has_icon && !watcher.has_readme);
    assert!(
        bare.iter()
            .filter(|plugin| plugin.kind == PluginKind::Builtin)
            .all(|plugin| plugin.has_icon && plugin.has_readme && plugin.summary.is_some()),
        "every built-in describes itself"
    );
    assert!(client
        .plugin()
        .icon("watcher")
        .await
        .unwrap()
        .image
        .is_none());
    assert!(client
        .plugin()
        .readme("watcher")
        .await
        .unwrap()
        .text
        .is_none());
    client.plugin().remove("watcher").await.expect("remove");

    let icon = png::png(64, 64);
    install_watcher_with_icon(&daemon, &client, &[], Some(&icon)).await;
    let listed = client.plugin().list().await.unwrap();
    let watcher = listed.iter().find(|plugin| plugin.id == "watcher").unwrap();
    assert!(watcher.has_icon);
    let image = client
        .plugin()
        .icon("watcher")
        .await
        .unwrap()
        .image
        .expect("the package's icon");
    assert_eq!(image.mime, "image/png");
    assert_eq!(
        image.bytes,
        base64::engine::general_purpose::STANDARD.encode(&icon)
    );

    let builtin = client.plugin().icon("servers").await.unwrap();
    assert_eq!(
        builtin.image.expect("the built-in's icon").mime,
        "image/png"
    );
    let readme = client.plugin().readme("servers").await.unwrap();
    assert!(readme
        .text
        .is_some_and(|text| text.starts_with("# Servers")));
}

#[cfg(unix)]
#[tokio::test]
async fn a_start_hook_flags_and_vetoes_and_a_stop_is_heard_only_within_the_plugins_scope() {
    use client::proto::plugin::EntryScope;

    let home = temp_home();
    write_fake_java(home.path());
    for (id, port) in [("ok", 41011), ("beta", 41012), ("veto", 41013)] {
        write_server(home.path(), id, port);
    }
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    install_watcher(&daemon, &client, &["ok"]).await;
    let server = |id: &str| EntryTarget::new(EntryKind::Server, id);
    let argv = |id: &str| argv_of(daemon.home.join("servers").join(id).join("data/argv.txt"));
    let mut notices = client.session().listen_drawing_plugins().await.unwrap();

    for id in ["ok", "beta", "veto"] {
        client.server().start(id).await.expect("start");
    }
    assert_eq!(&argv("ok").await[..3], ["-Xmx4G", "-jar", "server.jar"]);
    assert_eq!(
        &argv("beta").await[..2],
        ["-jar", "server.jar"],
        "the hook is asked for a server in the plugin's scope only"
    );

    client
        .plugin()
        .set_entries(
            "watcher",
            EntryScope {
                all: false,
                ids: vec!["ok".into(), "veto".into()],
            },
        )
        .await
        .expect("widen the scope");
    let refused = client.server().restart("veto").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&refused),
            ErrorInfo::HookVetoed { plugin, reason, .. } if plugin == "watcher" && reason == "no"
        ),
        "{refused:?}"
    );
    assert_eq!(
        client
            .server()
            .status("veto")
            .await
            .unwrap()
            .process
            .map(|p| p.state),
        Some(ProcessState::Running),
        "a vetoed restart leaves the server running"
    );

    fn hear(heard: &mut Vec<String>, event: &client::Event) {
        let message = event.payload["message"].as_str().unwrap_or_default();
        if event.topic == "plugin.notice"
            && (message.starts_with("noted:started") || message.starts_with("noted:stopped"))
        {
            heard.push(message.to_owned());
        }
    }
    let mut heard = Vec::new();
    for id in ["beta", "veto", "ok"] {
        client.entry().stop(&server(id), None).await.expect("stop");
        let exited = format!("server-{id}");
        loop {
            let event = tokio::time::timeout(Duration::from_secs(10), notices.recv())
                .await
                .expect("the process exited in time")
                .expect("daemon events");
            if event.topic == "process.exit" && event.payload["id"] == exited {
                break;
            }
            hear(&mut heard, &event);
        }
    }
    while heard.last().map(String::as_str) != Some("noted:stopped ok false None") {
        let event = tokio::time::timeout(Duration::from_secs(10), notices.recv())
            .await
            .expect("the plugin heard the stop in time")
            .expect("daemon events");
        hear(&mut heard, &event);
    }
    assert_eq!(
        heard,
        [
            "noted:started ok",
            "noted:stopped veto false None",
            "noted:stopped ok false None"
        ],
        "beta was never in scope, and veto only after the scope was widened"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn an_update_a_plugin_asked_for_does_not_ask_that_plugin_to_flag_the_restart() {
    let home = temp_home();
    write_fake_java(home.path());
    write_server_of(home.path(), "ok", 41021, "gone.loom");
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    let data = install_watcher(&daemon, &client, &["ok"]).await;
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("target"), "ok").unwrap();
    let argv_file = daemon.home.join("servers/ok/data/argv.txt");
    let argv = || argv_of(argv_file.clone());

    client.server().start("ok").await.expect("start");
    assert_eq!(
        &argv().await[..3],
        ["-Xmx4G", "-jar", "server.jar"],
        "a start nobody in the hook's chain asked for is flagged"
    );

    std::fs::remove_file(&argv_file).unwrap();
    client
        .plugin()
        .run(&run_of("e2e-update", "watcher", "update"), |_| {}, |_| {})
        .await
        .expect("update");
    assert_ne!(
        std::fs::read_to_string(data.join("update")).unwrap(),
        "ok",
        "the flavor's plugin is gone, so the version does not change"
    );
    assert_eq!(
        &argv().await[..2],
        ["-jar", "server.jar"],
        "the restart the plugin asked for is not put to that plugin"
    );
}

#[tokio::test]
async fn a_plugin_guarding_content_installs_vetoes_or_warns_once_the_install_is_resolved() {
    use client::proto::minecraft::ProvisionPhase;
    use client::proto::plugin::{Choice, EntryScope};
    use client::proto::warning::WarningInfo;

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    let server_dir = daemon.home.join("servers").join("smp");
    std::fs::create_dir_all(&server_dir).unwrap();
    std::fs::write(
        server_dir.join("server.json"),
        r#"{"schemaVersion":1,"id":"smp","name":"smp","createdUnix":0,"gamePort":25565,"phase":"ready","profile":{"flavor":"vanilla","gameVersion":"1.21"}}"#,
    )
    .unwrap();

    for (id, manifest) in [
        ("guard", ""),
        (
            "acme",
            "[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\"]\n",
        ),
    ] {
        let package = daemon.home.join(format!("pkg-{id}"));
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(
            package.join("plugin.toml"),
            format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{manifest}"),
        )
        .unwrap();
        let guest = if id == "acme" { "source" } else { id };
        std::fs::copy(service_guest(guest), package.join("plugin.wasm")).unwrap();
        let path = package.to_string_lossy().into_owned();
        let inspection = client.plugin().inspect(&path).await.expect("inspect");
        let everywhere = Choice {
            entries: EntryScope {
                all: true,
                ..Default::default()
            },
            ..Default::default()
        };
        client
            .plugin()
            .install(&path, &inspection.approval_digest, everywhere)
            .await
            .expect("install");
    }

    let target = EntryTarget::new(EntryKind::Server, "smp");
    let install = |project: &'static str| {
        let phases = Arc::new(Mutex::new(Vec::new()));
        let seen = phases.clone();
        let spec = ContentAddSpec {
            kind: ContentKind::DataPack,
            source: "acme.acme".into(),
            items: vec![ContentAddItem {
                project: project.into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let (client, target) = (&client, &target);
        async move {
            let outcome = client
                .content()
                .add(target, spec, move |p| seen.lock().unwrap().push(p.phase))
                .await;
            (outcome, phases)
        }
    };

    let (refused, phases) = install("evil").await;
    assert_eq!(
        client::error_info(&refused.expect_err("the guard vetoes the install")),
        ErrorInfo::HookVetoed {
            plugin: "guard".into(),
            hook: "before-content-install".into(),
            reason: "no evil".into()
        }
    );
    assert!(
        !phases.lock().unwrap().contains(&ProvisionPhase::Content),
        "nothing was fetched"
    );
    let listed = client
        .content()
        .list(&target, ContentKind::DataPack)
        .await
        .expect("list");
    assert!(listed.items.is_empty(), "a veto changes nothing");

    let (warned, _) = install("risky").await;
    let done = warned.expect("a warning lets the install go ahead");
    assert_eq!(
        done.warnings,
        [WarningInfo::ContentInstallWarned {
            plugin: "guard".into(),
            detail: "risky".into()
        }]
    );
}

struct Repo {
    publisher: Publisher,
    author: minisign::KeyPair,
    sequence: u64,
}

impl Repo {
    async fn new(name: &str) -> Self {
        let mut publisher = Publisher::new(name).await;
        let author = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let wasm = std::fs::read(service_guest("tour")).unwrap();
        let key = author.pk.to_base64();
        for (version, schedule, widgets, pages, interfaces) in [
            (
                "1.0.0",
                "",
                &["status", "legacy"][..],
                &["inbox", "queue"][..],
                &[][..],
            ),
            (
                "1.1.0",
                "[[schedules]]\nid = \"nightly\"\nevery = \"1h\"\n",
                &["status"][..],
                &["inbox"][..],
                &["hestia:servers/server-read"][..],
            ),
        ] {
            let declared: String = widgets
                .iter()
                .map(|id| {
                    format!(
                        "[[contributes.widgets]]\nid = \"{id}\"\ntitle = \"{id}\"\ntarget = \"library\"\n"
                    )
                })
                .chain(pages.iter().map(|id| {
                    format!(
                        "[[contributes.pages]]\nid = \"{id}\"\ntitle = \"{id}\"\nslot = \"nav\"\n"
                    )
                }))
                .collect();
            let manifest = format!(
                "id = \"quiet\"\nname = \"Quiet\"\nversion = \"{version}\"\n{schedule}[[commands]]\nname = \"badge\"\n[[commands.args]]\nname = \"set\"\n[[commands]]\nname = \"trap\"\n{declared}"
            );
            let mut bundle = kernel::Bundle::default();
            bundle
                .insert(
                    "ui/hestia.json",
                    serde_json::json!({
                        "schemaVersion": 1,
                        "ui": "0.1.0",
                        "packages": { "hestia:kernel": "0.1.0", "hestia:servers": "0.1.0" },
                        "interfaces": interfaces,
                        "contributions": { "widgets": widgets, "pages": { "nav": pages } },
                    })
                    .to_string()
                    .into_bytes(),
                )
                .unwrap();
            bundle
                .insert("ui/index.js", b"export default {}".to_vec())
                .unwrap();
            let statement = kernel::statement(
                "quiet",
                version,
                manifest.as_bytes(),
                Some(&wasm),
                None,
                None,
                &bundle,
            );
            let signature = sign(&author, &statement, "hestia-hplugin");
            let archive = kernel::Hplugin::pack(
                manifest.as_bytes(),
                Some(&wasm),
                None,
                None,
                &bundle,
                &signature,
            )
            .unwrap();
            publisher.list("quiet", &key, version, archive, None);
        }
        publisher.plugins[0]["name"] = serde_json::json!("Quiet");
        publisher.plugins[0]["summary"] = serde_json::json!("Says nothing");
        Repo {
            publisher,
            author,
            sequence: 0,
        }
    }

    fn link(&self) -> String {
        self.publisher.link()
    }

    fn signer(&self) -> String {
        self.publisher.fingerprint()
    }

    fn prepare_install(daemon: &Daemon) {
        let data = kernel::sandbox_root(&daemon.home).join("quiet");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("mode"), "free").unwrap();
    }

    fn fingerprint(&self) -> String {
        kernel::Signer::parse(&self.author.pk.to_base64())
            .unwrap()
            .fingerprint()
    }

    fn publish(&mut self, revoked: &[&str]) {
        self.sequence += 1;
        self.publisher.revoked = revoked
            .iter()
            .map(|version| serde_json::json!({ "id": "quiet", "version": version }))
            .collect();
        let week = 7 * 24 * 3600;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        self.publisher.publish(self.sequence, now + week);
    }

    fn publish_forged(&mut self) {
        self.sequence += 1;
        let forger = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let name = self.publisher.name.clone();
        self.publisher
            .publish_as(&name, self.sequence, now + 3600, &forger);
    }

    fn go_dark(&self) {
        let mut site = self.publisher.site.lock().unwrap();
        site.remove("/index.json");
        site.remove("/index.json.minisig");
    }
}

async fn restored(client: &Client, id: &str) {
    let enabled = async {
        loop {
            let plugins = client.plugin().list().await.expect("plugin.list");
            if plugins
                .iter()
                .any(|p| p.id == id && p.state == client::proto::plugin::PluginState::Enabled)
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), enabled)
        .await
        .expect("the plugin is restored");
}

async fn changed_before_marker(
    client: &Client,
    events: &mut client::Listener,
    marker: &str,
) -> Vec<serde_json::Value> {
    client
        .config()
        .set("defaults.jvm-args", serde_json::json!(marker))
        .await
        .expect("config.set");
    let mut seen = Vec::new();
    loop {
        let event = tokio::time::timeout(Duration::from_secs(10), events.recv())
            .await
            .expect("an event within the timeout")
            .expect("the stream is open");
        if event.topic != "changed" {
            continue;
        }
        if event.payload["scope"] == "config" {
            return seen;
        }
        seen.push(event.payload);
    }
}

#[tokio::test]
async fn browsing_lists_the_catalogue_and_applies_what_an_index_revokes() {
    use client::proto::plugin::{PluginReleaseParams, PluginState};

    let (daemon, client) = spawn_daemon().await;
    let mut main = Repo::new("main").await;
    main.publish(&["1.1.0"]);
    let plugin = client.plugin();
    plugin
        .add_repository(&main.link(), &main.signer())
        .await
        .expect("add");
    let release = PluginReleaseParams {
        repository: "main".into(),
        id: "quiet".into(),
        version: Some("1.0.0".into()),
    };
    let inspection = plugin.inspect_release(&release).await.expect("inspect");
    Repo::prepare_install(&daemon);
    let mut events = client.session().listen(None);
    client
        .session()
        .call::<client::proto::events::EventsSubscribe>(&Default::default())
        .await
        .expect("events.subscribe");
    plugin
        .install_release(release, &inspection.approval_digest, Default::default())
        .await
        .expect("install");
    changed_before_marker(&client, &mut events, "-Xmx1G").await;

    let indexes = daemon.home.join("meta").join("indexes").join("main");
    assert!(indexes.join("index.json").is_file() && indexes.join("index.json.minisig").is_file());

    let listed = plugin.browse().await.expect("browse");
    assert_eq!(listed.entries.len(), 1);
    let entry = &listed.entries[0];
    assert_eq!(
        (
            entry.repository.as_str(),
            entry.id.as_str(),
            entry.name.as_str(),
            entry.summary.as_str(),
            entry.version.as_str(),
            entry.icon
        ),
        ("main", "quiet", "Quiet", "Says nothing", "1.0.0", false),
        "the revoked 1.1.0 is not offered"
    );
    assert_eq!(entry.author, main.fingerprint());
    assert!(listed.revoked.is_empty() && listed.failed.is_empty() && listed.stale.is_empty());
    let plugins_changed =
        |seen: &[serde_json::Value]| seen.iter().filter(|p| p["scope"] == "plugins").count();
    assert_eq!(
        plugins_changed(&changed_before_marker(&client, &mut events, "-Xmx2G").await),
        0,
        "a browse that revokes nothing publishes nothing"
    );

    main.publish(&["1.0.0", "1.1.0"]);
    let revoking = plugin.browse().await.expect("browse");
    let revoked: Vec<_> = revoking
        .revoked
        .iter()
        .map(|r| (r.id.as_str(), r.version.as_str(), r.repository.as_str()))
        .collect();
    assert_eq!(revoked, [("quiet", "1.0.0", "main")]);
    assert!(revoking.entries.is_empty(), "no release is left to offer");
    let listed = plugin.list().await.expect("plugin.list");
    let quiet = listed.iter().find(|p| p.id == "quiet").unwrap();
    assert_eq!(quiet.state, PluginState::Failed);
    let seen = changed_before_marker(&client, &mut events, "-Xmx3G").await;
    assert_eq!(
        seen,
        [serde_json::json!({ "scope": "plugins", "ids": ["quiet"] })]
    );

    main.publish_forged();
    let forged = plugin.browse().await.expect("browse");
    assert!(
        forged.stale.is_empty() && forged.entries.is_empty(),
        "an index that fails verification is not replaced by the stored copy"
    );
    assert_eq!(forged.failed.len(), 1);
    assert_eq!(forged.failed[0].repository, "main");
    assert!(indexes.join("index.json").is_file());

    plugin.remove_repository("main").await.expect("remove");
    assert!(
        !indexes.exists(),
        "removing a repository deletes its stored index"
    );

    let sibling = daemon.home.join("meta").join("indexes-sibling");
    std::fs::create_dir_all(&sibling).unwrap();
    for id in ["../indexes-sibling", "no-such-repository"] {
        plugin
            .remove_repository(id)
            .await
            .expect_err("an unknown repository is refused");
    }
    assert!(
        sibling.is_dir(),
        "an id cannot name a path outside the indexes"
    );
}

#[tokio::test]
async fn browsing_offline_answers_from_the_stored_index_unless_it_no_longer_verifies() {
    let home = temp_home();
    let (mut daemon, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    let mut repos = Vec::new();
    for name in ["main", "bent", "gone", "old"] {
        let mut repo = Repo::new(name).await;
        repo.publish(&[]);
        client
            .plugin()
            .add_repository(&repo.link(), &repo.signer())
            .await
            .expect("add");
        repos.push(repo);
    }
    let indexes = home.path().join("meta").join("indexes");
    let first = ["index.json", "index.json.minisig"]
        .map(|file| (file, std::fs::read(indexes.join("old").join(file)).unwrap()));
    repos[3].publish(&[]);
    client.plugin().browse().await.expect("browse");
    for (file, bytes) in first {
        std::fs::write(indexes.join("old").join(file), bytes).unwrap();
    }
    let bent = indexes.join("bent").join("index.json");
    let mut body = std::fs::read(&bent).unwrap();
    body.push(b' ');
    std::fs::write(&bent, body).unwrap();
    std::fs::remove_dir_all(indexes.join("gone")).unwrap();

    client.daemon().stop(false).await.expect("daemon.stop");
    daemon.wait_exit();
    repos.iter().for_each(Repo::go_dark);
    let (_restarted, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;

    let listed = client.plugin().browse().await.expect("browse");
    assert_eq!(listed.stale, ["main"]);
    assert_eq!(listed.entries.len(), 1);
    assert_eq!(listed.entries[0].repository, "main");
    assert_eq!(listed.entries[0].author, repos[0].fingerprint());
    let mut failed: Vec<_> = listed
        .failed
        .iter()
        .map(|f| f.repository.as_str())
        .collect();
    failed.sort_unstable();
    assert_eq!(failed, ["bent", "gone", "old"]);
    for discarded in ["bent", "old"] {
        assert!(
            !indexes.join(discarded).exists(),
            "{discarded}: a copy that fails to verify is deleted"
        );
    }
    assert!(indexes.join("main").is_dir());

    let release = client::proto::plugin::PluginReleaseParams {
        repository: "main".into(),
        id: "quiet".into(),
        version: None,
    };
    let refused = client.plugin().inspect_release(&release).await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&refused),
            ErrorInfo::DownloadFailed { .. }
        ),
        "the stored index never authorises an inspection: {refused}"
    );
}

#[tokio::test]
async fn an_update_that_asks_for_more_applies_only_with_the_digest_of_what_was_shown() {
    use client::proto::plugin::{
        GrantAdditions, GrantedSchedule, PluginReleaseParams, PluginUiBundle, PluginUiBundleParams,
        PluginUiFrame, PluginUiFrameParams,
    };

    let (daemon, client) = spawn_daemon().await;
    let mut main = Repo::new("main").await;
    main.publish(&[]);
    let plugin = client.plugin();
    plugin
        .add_repository(&main.link(), &main.signer())
        .await
        .expect("add");
    Repo::prepare_install(&daemon);
    let release = PluginReleaseParams {
        repository: "main".into(),
        id: "quiet".into(),
        version: Some("1.0.0".into()),
    };
    let first = plugin.inspect_release(&release).await.expect("inspect");
    plugin
        .install_release(release, &first.approval_digest, Default::default())
        .await
        .expect("install");

    let found = plugin.updates().await.expect("updates");
    assert_eq!(
        found
            .updates
            .iter()
            .map(|u| (u.id.as_str(), u.installed.as_str(), u.available.as_str()))
            .collect::<Vec<_>>(),
        [("quiet", "1.0.0", "1.1.0")]
    );

    let inspected = plugin.inspect_update("quiet").await.expect("inspect");
    assert!(inspected.widened);
    let GrantAdditions {
        permissions,
        requires,
        dependencies,
        contributes,
        schedules,
        new_optional,
    } = inspected.added.clone();
    assert_eq!(
        permissions
            .iter()
            .map(|p| p.permission.as_str())
            .collect::<Vec<_>>(),
        ["servers:read"],
        "what the new bundle imports"
    );
    assert_eq!(
        schedules,
        vec![GrantedSchedule {
            id: "nightly".into(),
            every: "1h".into()
        }],
        "only what the update gained"
    );
    assert_eq!(requires, ["hestia:servers"], "the package it now imports");
    assert!(
        dependencies.is_empty() && contributes.is_empty() && new_optional.is_empty(),
        "nothing else was added"
    );

    let session = client.session();
    let bundle = || async move {
        session
            .call::<PluginUiBundle>(&PluginUiBundleParams {
                plugin: "quiet".into(),
                locale: None,
            })
            .await
    };
    let frame = |digest: String| async move {
        session
            .call::<PluginUiFrame>(&PluginUiFrameParams {
                plugin: "quiet".into(),
                digest,
            })
            .await
    };
    let running = bundle().await.expect("bundle").digest;

    let stale = plugin.update("quiet", "stale", None).await.unwrap_err();
    assert_eq!(
        client::error_info(&stale),
        ErrorInfo::PluginChanged {
            plugin: "quiet".into()
        }
    );
    let still = plugin.list().await.expect("plugin.list");
    assert_eq!(
        still.iter().find(|p| p.id == "quiet").unwrap().version,
        "1.0.0"
    );
    assert_eq!(
        bundle().await.expect("bundle").digest,
        running,
        "the old bundle is still what a frame starts from"
    );
    frame(running.clone()).await.expect("the old frame runs");

    let applied = plugin
        .update("quiet", &inspected.inspection.approval_digest, None)
        .await
        .expect("update");
    assert_eq!(applied.version, "1.1.0");
    assert_ne!(bundle().await.expect("bundle").digest, running);
    let gone = frame(running).await.unwrap_err();
    assert!(
        matches!(client::error_info(&gone), ErrorInfo::PluginChanged { .. }),
        "the old digest no longer starts: {gone}"
    );
}

#[tokio::test]
async fn a_plugins_ui_state_outlives_a_restart_and_an_update_but_not_a_disable_or_a_removal() {
    use client::proto::plugin::{PluginReleaseParams, PluginUiStateParams};

    let home = temp_home();
    let (mut daemon, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    let mut main = Repo::new("main").await;
    main.publish(&[]);
    let plugin = client.plugin();
    plugin
        .add_repository(&main.link(), &main.signer())
        .await
        .expect("add");
    Repo::prepare_install(&daemon);
    let release = PluginReleaseParams {
        repository: "main".into(),
        id: "quiet".into(),
        version: Some("1.0.0".into()),
    };
    let inspection = plugin.inspect_release(&release).await.expect("inspect");
    plugin
        .install_release(release, &inspection.approval_digest, Default::default())
        .await
        .expect("install");
    let document = home.path().join("plugins/quiet/ui.json");
    assert!(plugin.ui_state("quiet").await.unwrap().keep_live.is_empty());
    assert!(!document.exists(), "reading writes nothing");

    let set = |paused, keep_live: Option<&[&str]>| PluginUiStateParams {
        id: "quiet".into(),
        paused,
        keep_live: keep_live.map(|ids| ids.iter().map(|id| id.to_string()).collect()),
    };
    for refused in [
        PluginUiStateParams {
            id: "servers".into(),
            paused: Some(true),
            ..Default::default()
        },
        set(None, Some(&["nothing"])),
    ] {
        plugin
            .set_ui_state(&refused)
            .await
            .expect_err("a built-in, or a widget the plugin does not declare, is refused");
    }
    assert!(!document.exists(), "a refusal writes nothing");

    let mut events = client.session().listen(None);
    client
        .session()
        .call::<client::proto::events::EventsSubscribe>(&Default::default())
        .await
        .expect("events.subscribe");
    changed_before_marker(&client, &mut events, "-Xmx1G").await;
    let stored = plugin
        .set_ui_state(&set(Some(true), Some(&["status", "legacy", "status"])))
        .await
        .expect("set-state");
    assert!(stored.paused);
    assert_eq!(stored.keep_live, ["status", "legacy"]);
    let seen = changed_before_marker(&client, &mut events, "-Xmx2G").await;
    assert_eq!(
        seen.iter().filter(|p| p["scope"] == "plugins").count(),
        1,
        "{seen:?}"
    );
    let resumed = plugin.set_ui_state(&set(Some(false), None)).await.unwrap();
    assert!(!resumed.paused && resumed.keep_live == ["status", "legacy"]);
    plugin.set_ui_state(&set(Some(true), None)).await.unwrap();

    client.daemon().stop(false).await.expect("daemon.stop");
    daemon.wait_exit();
    let (mut daemon, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    restored(&client, "quiet").await;
    let kept = client.plugin().ui_state("quiet").await.unwrap();
    assert!(
        kept.paused && kept.keep_live == ["status", "legacy"],
        "{kept:?}"
    );

    let inspected = client
        .plugin()
        .inspect_update("quiet")
        .await
        .expect("inspect");
    client
        .plugin()
        .update("quiet", &inspected.inspection.approval_digest, None)
        .await
        .expect("update");
    let updated = client.plugin().ui_state("quiet").await.unwrap();
    assert!(
        !updated.paused && updated.keep_live == ["status"],
        "an update clears the pause and drops a widget the new version no longer declares: {updated:?}"
    );
    assert!(document.is_file(), "the swap carried the document");
    client
        .plugin()
        .set_ui_state(&set(None, Some(&["status"])))
        .await
        .expect("the stored list can be written back");

    client
        .plugin()
        .set_ui_state(&set(Some(true), None))
        .await
        .unwrap();
    client
        .plugin()
        .disable("quiet", false)
        .await
        .expect("disable");
    let disabled = client.plugin().ui_state("quiet").await.unwrap();
    assert!(!disabled.paused && disabled.keep_live == ["status"]);

    client.plugin().remove("quiet").await.expect("remove");
    assert!(!document.exists() && !home.path().join("plugins/quiet").exists());
    let gone = client.plugin().ui_state("quiet").await.unwrap_err();
    assert!(matches!(
        client::error_info(&gone),
        ErrorInfo::PluginNotFound { .. }
    ));
    client.daemon().stop(false).await.expect("daemon.stop");
    daemon.wait_exit();
}

#[tokio::test]
async fn a_plugins_badges_outlive_a_restart_and_an_update_keeps_only_the_pages_it_still_declares() {
    use client::proto::plugin::{PluginBadge, PluginReleaseParams, PluginRunParams, PluginState};

    let home = temp_home();
    let (mut daemon, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    let mut main = Repo::new("main").await;
    main.publish(&[]);
    let plugin = client.plugin();
    plugin
        .add_repository(&main.link(), &main.signer())
        .await
        .expect("add");
    Repo::prepare_install(&daemon);
    let release = PluginReleaseParams {
        repository: "main".into(),
        id: "quiet".into(),
        version: Some("1.0.0".into()),
    };
    let inspection = plugin.inspect_release(&release).await.expect("inspect");
    plugin
        .install_release(release, &inspection.approval_digest, Default::default())
        .await
        .expect("install");
    assert!(plugin.badges().await.unwrap().is_empty());

    let badge = |page: &str, count| PluginBadge {
        plugin: "quiet".into(),
        page: page.into(),
        count,
    };
    async fn set(client: &Client, args: &str) -> Result<(), client::IpcError> {
        let params = PluginRunParams {
            id: format!("e2e-badge-{args}"),
            plugin: "quiet".into(),
            command: "badge".into(),
            args: serde_json::json!({ "set": args }).to_string(),
            locale: None,
        };
        client.plugin().run(&params, |_| {}, |_| {}).await
    }

    let mut events = client.session().listen(None);
    client
        .session()
        .call::<client::proto::events::EventsSubscribe>(&Default::default())
        .await
        .expect("events.subscribe");
    changed_before_marker(&client, &mut events, "-Xmx1G").await;
    set(&client, "inbox dot").await.expect("a dot");
    set(&client, "queue 7").await.expect("a count");
    let seen = changed_before_marker(&client, &mut events, "-Xmx2G").await;
    assert_eq!(
        seen.iter()
            .filter(|p| p["scope"] == "badges" && p["ids"] == serde_json::json!(["quiet"]))
            .count(),
        2,
        "{seen:?}"
    );
    assert!(
        seen.iter().all(|p| p["scope"] != "plugins"),
        "a badge is not a plugins change: {seen:?}"
    );
    assert_eq!(
        plugin.badges().await.unwrap(),
        [badge("inbox", None), badge("queue", Some(7))]
    );

    let ghost = set(&client, "ghost dot").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&ghost),
            ErrorInfo::PluginFailed { detail, .. } if detail.contains("Invalid(\"page\")")
        ),
        "a page the plugin does not declare is refused: {ghost}"
    );
    set(&client, "inbox dot").await.expect("the same dot again");
    set(&client, "queue 0").await.expect("zero clears");
    set(&client, "queue 4").await.expect("a count");
    set(&client, "inbox none").await.expect("none clears");
    set(&client, "inbox dot").await.expect("a dot");
    let seen = changed_before_marker(&client, &mut events, "-Xmx3G").await;
    assert_eq!(
        seen.iter().filter(|p| p["scope"] == "badges").count(),
        4,
        "a refusal and a repeat publish nothing: {seen:?}"
    );

    client.daemon().stop(false).await.expect("daemon.stop");
    daemon.wait_exit();
    let (mut daemon, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    restored(&client, "quiet").await;
    assert_eq!(
        client.plugin().badges().await.unwrap(),
        [badge("inbox", None), badge("queue", Some(4))]
    );

    let inspected = client
        .plugin()
        .inspect_update("quiet")
        .await
        .expect("inspect");
    client
        .plugin()
        .update("quiet", &inspected.inspection.approval_digest, None)
        .await
        .expect("update");
    assert_eq!(
        client.plugin().badges().await.unwrap(),
        [badge("inbox", None)],
        "the update dropped the queue page and kept the inbox"
    );

    async fn state(client: &Client) -> Option<PluginState> {
        client
            .plugin()
            .list()
            .await
            .expect("plugin.list")
            .into_iter()
            .find(|p| p.id == "quiet")
            .map(|p| p.state)
    }
    for attempt in 0..10 {
        if state(&client).await == Some(PluginState::Disabled) {
            break;
        }
        let params = PluginRunParams {
            id: format!("e2e-badge-trap-{attempt}"),
            plugin: "quiet".into(),
            command: "trap".into(),
            args: "{}".into(),
            locale: None,
        };
        assert!(client.plugin().run(&params, |_| {}, |_| {}).await.is_err());
    }
    assert_eq!(state(&client).await, Some(PluginState::Disabled));
    client.plugin().enable("quiet").await.expect("enable");
    let cleared = async {
        while !client.plugin().badges().await.unwrap().is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), cleared)
        .await
        .expect("a trap-limit disable clears them");
    set(&client, "inbox dot").await.expect("a dot");

    client
        .plugin()
        .disable("quiet", false)
        .await
        .expect("disable");
    assert!(client.plugin().badges().await.unwrap().is_empty());
    client.plugin().enable("quiet").await.expect("enable");
    assert!(
        client.plugin().badges().await.unwrap().is_empty(),
        "a disable clears them"
    );
    client.daemon().stop(false).await.expect("daemon.stop");
    daemon.wait_exit();
}

#[tokio::test]
async fn a_refused_secret_never_echoes_its_value() {
    const SECRET: &str = "hunter2-sentinel";

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    install_tour(&daemon, &client, "vault", &[]).await;

    let huge = SECRET.repeat(5000);
    let refusals = [
        (
            "nothing-here",
            serde_json::json!({ "id": "nothing-here", "key": "token", "value": SECRET }),
        ),
        (
            "servers",
            serde_json::json!({ "id": "servers", "key": "token", "value": SECRET }),
        ),
        (
            "empty key",
            serde_json::json!({ "id": "vault", "key": "", "value": SECRET }),
        ),
        (
            "huge value",
            serde_json::json!({ "id": "vault", "key": "token", "value": huge }),
        ),
        (
            "number value",
            serde_json::json!({ "id": "vault", "key": "token", "value": 424242 }),
        ),
        ("bare string", serde_json::json!(SECRET)),
    ];
    for (case, payload) in refusals {
        let response = client
            .session()
            .call_raw("plugin.secret.set", payload, Duration::from_secs(10))
            .await
            .expect("plugin.secret.set");
        let text = response.error.expect("a refusal").to_string();
        for leaked in [SECRET, "424242"] {
            assert!(!text.contains(leaked), "{case} echoed the value: {text}");
        }
    }

    client
        .plugin()
        .set_secret("vault", "token", SECRET)
        .await
        .expect("a plugin that asks for secrets stores one");
}

async fn listing_icon(
    client: &Client,
    plugin: &str,
) -> Result<client::proto::image::ImageFetchResult, client::IpcError> {
    client
        .session()
        .call::<client::proto::image::ImageFetch>(&client::proto::image::ImageFetchParams {
            repository: "main".into(),
            plugin: plugin.into(),
            ..Default::default()
        })
        .await
}

#[tokio::test]
async fn a_listing_icon_is_held_to_its_index_and_served_from_the_cache_offline_and_after_a_restart()
{
    use client::proto::image::{ImageFetch, ImageFetchParams};
    use sha2::{Digest, Sha256};

    let home = temp_home();
    let (mut daemon, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    let mut repo = Repo::new("main").await;
    let author = repo.author.pk.to_base64();
    let sha = |bytes: &[u8]| hex::encode(Sha256::digest(bytes));
    let good = png::png(64, 64);
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"/>"#.to_vec();
    let own = repo.publisher.base.replacen("http://", "https://", 1);
    let elsewhere = "https://elsewhere.example".to_owned();
    struct Listed {
        id: &'static str,
        body: Vec<u8>,
        digest: String,
        size: usize,
        host: String,
    }
    let served = |id, body: Vec<u8>, host: &str| Listed {
        id,
        digest: sha(&body),
        size: body.len(),
        body,
        host: host.to_owned(),
    };
    let listed = [
        served("good", good.clone(), &own),
        served("uncached", png::png(48, 48), &own),
        served("late", png::png(40, 40), &own),
        Listed {
            digest: sha(b"other"),
            ..served("mismatch", good.clone(), &own)
        },
        Listed {
            size: 10,
            ..served("oversize", good.clone(), &own)
        },
        served("skewed", png::png(64, 32), &own),
        served("vector", svg, &own),
        served("elsewhere", good.clone(), &elsewhere),
    ];
    for Listed {
        id,
        body,
        digest,
        size,
        host,
    } in listed
    {
        repo.publisher.put(&format!("/{id}.png"), body);
        repo.publisher.plugins.push(serde_json::json!({
            "id": id,
            "author": author,
            "releases": [],
            "icon": { "url": format!("{host}/{id}.png"), "sha256": digest.to_uppercase(), "size": size },
        }));
    }
    repo.publish(&[]);
    client
        .plugin()
        .add_repository(&repo.link(), &repo.signer())
        .await
        .expect("add");

    for plugin in ["mismatch", "oversize", "skewed", "vector", "elsewhere"] {
        let refused = listing_icon(&client, plugin).await.unwrap_err();
        assert!(
            matches!(
                client::error_info(&refused),
                ErrorInfo::DownloadFailed { .. }
            ),
            "{plugin}: {refused}"
        );
    }
    for (url, source) in [("https://cdn.example/a.png", ""), ("", "modrinth")] {
        let both = client
            .session()
            .call::<ImageFetch>(&ImageFetchParams {
                url: url.into(),
                source: source.into(),
                repository: "main".into(),
                plugin: "good".into(),
                ..Default::default()
            })
            .await
            .unwrap_err();
        assert!(
            matches!(
                client::error_info(&both),
                ErrorInfo::MutuallyExclusive { .. }
            ),
            "{both}"
        );
    }
    let unlisted = listing_icon(&client, "quiet").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&unlisted),
            ErrorInfo::PluginIconNotFound { .. }
        ),
        "a listing without an icon has none to serve: {unlisted}"
    );

    let fetched = listing_icon(&client, "good").await.expect("fetched");
    assert_eq!(fetched.mime, "image/png");
    assert_eq!(
        fetched.bytes,
        base64::engine::general_purpose::STANDARD.encode(&good)
    );

    std::fs::remove_dir_all(home.path().join("meta").join("indexes").join("main"))
        .expect("the stored index");
    listing_icon(&client, "late")
        .await
        .expect("served from the accepted index while online, whatever is on disk");

    repo.publisher.plugins[1]["icon"]["sha256"] = serde_json::json!(sha(b"changed"));
    repo.publish(&[]);
    client.plugin().browse().await.expect("browse");
    listing_icon(&client, "good")
        .await
        .expect_err("a cached copy that no longer matches its listing is not served");
    repo.publisher.plugins[1]["icon"]["sha256"] = serde_json::json!(sha(&good));
    repo.publish(&[]);
    client.plugin().browse().await.expect("browse");

    client
        .config()
        .set("network.offline", serde_json::json!(true))
        .await
        .expect("config.set");
    repo.publisher.site.lock().unwrap().remove("/good.png");
    assert_eq!(
        listing_icon(&client, "good").await.expect("cached").bytes,
        fetched.bytes
    );
    let offline = listing_icon(&client, "uncached").await.unwrap_err();
    assert!(
        matches!(client::error_info(&offline), ErrorInfo::OfflineMode),
        "{offline}"
    );

    client.daemon().stop(false).await.expect("daemon.stop");
    daemon.wait_exit();
    repo.go_dark();
    let (_restarted, client) = spawn_daemon_at(home.path().to_path_buf(), None).await;
    assert_eq!(
        listing_icon(&client, "good")
            .await
            .expect("served from the stored index and the cache")
            .bytes,
        fetched.bytes
    );
}

fn ui_json(interfaces: &[&str], topics: &[&str]) -> String {
    serde_json::json!({
        "schemaVersion": 1,
        "ui": "0.1.0",
        "packages": {
            "hestia:kernel": "0.1.0",
            "hestia:servers": "0.1.0",
            "wasi:http": "0.2.6",
        },
        "interfaces": interfaces,
        "topics": topics,
    })
    .to_string()
}

async fn install_ui(
    daemon: &Daemon,
    client: &Client,
    id: &str,
    component: Option<&str>,
    ui: String,
    servers: Option<&[&str]>,
) {
    install_ui_with(daemon, client, id, component, ui, servers, "").await
}

async fn install_ui_with(
    daemon: &Daemon,
    client: &Client,
    id: &str,
    component: Option<&str>,
    ui: String,
    servers: Option<&[&str]>,
    manifest: &str,
) {
    use client::proto::plugin::{Choice, EntryScope};

    let package = daemon.home.join(format!("pkg-{id}"));
    std::fs::create_dir_all(package.join("ui")).unwrap();
    std::fs::write(
        package.join("plugin.toml"),
        format!(
            "id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\nui_entry = \"ui/main.js\"\n{manifest}"
        ),
    )
    .unwrap();
    std::fs::write(package.join("ui/hestia.json"), ui).unwrap();
    std::fs::write(package.join("ui/main.js"), "start();").unwrap();
    if let Some(guest) = component {
        std::fs::copy(service_guest(guest), package.join("plugin.wasm")).unwrap();
        let data = kernel::sandbox_root(&daemon.home).join(id);
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("mode"), "free").unwrap();
    }
    let path = package.to_string_lossy().into_owned();
    let inspection = client.plugin().inspect(&path).await.expect("inspect");
    let choice = Choice {
        entries: match servers {
            Some(ids) => EntryScope {
                all: false,
                ids: ids.iter().map(|id| id.to_string()).collect(),
            },
            None => EntryScope {
                all: true,
                ids: Vec::new(),
            },
        },
        ..Choice::default()
    };
    client
        .plugin()
        .install(&path, &inspection.approval_digest, choice)
        .await
        .expect("install");
}

async fn ui_call(
    client: &Client,
    plugin: &str,
    interface: &str,
    function: &str,
    args: Vec<serde_json::Value>,
) -> client::proto::plugin::PluginUiReply {
    use client::proto::plugin::{PluginUiCall, PluginUiCallParams};

    client
        .session()
        .call::<PluginUiCall>(&PluginUiCallParams {
            plugin: plugin.into(),
            interface: interface.into(),
            function: function.into(),
            args,
        })
        .await
        .expect("plugin.ui.call")
}

#[tokio::test]
async fn a_ui_call_runs_as_its_plugin_under_its_grant_scope_and_rate() {
    use client::proto::plugin::PluginFault;

    let home = temp_home();
    write_server(home.path(), "alpha", 41101);
    write_server(home.path(), "beta", 41102);
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    install_ui(
        &daemon,
        &client,
        "panel",
        None,
        ui_json(&["hestia:servers/server-read", "hestia:kernel/app"], &[]),
        Some(&["alpha"]),
    )
    .await;
    let call = |interface: &'static str, function: &'static str, args: Vec<serde_json::Value>| {
        ui_call(&client, "panel", interface, function, args)
    };

    let served = client
        .session()
        .call::<client::proto::plugin::PluginUiPackages>(&Default::default())
        .await
        .expect("plugin.ui.packages")
        .packages;
    assert_eq!(served["hestia:kernel"], "0.1.0");
    assert_eq!(served["hestia:servers"], "0.1.0");
    assert!(!served.contains_key("hestia:probe"));

    let listed = call("hestia:servers/server-read", "list", vec![]).await;
    assert_eq!(listed.error, None);
    let servers = listed.value.as_array().expect("a list");
    assert_eq!(
        servers
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["alpha"],
        "the list holds only what the plugin's entries reach"
    );
    for (interface, function, args, refused) in [
        (
            "hestia:servers/server-read",
            "details",
            vec![serde_json::json!("beta")],
            PluginFault::Denied("servers:read".into()),
        ),
        (
            "hestia:servers/server-control",
            "start",
            vec![serde_json::json!("alpha")],
            PluginFault::Denied("servers:control".into()),
        ),
        (
            "hestia:kernel/secrets",
            "get",
            vec![serde_json::json!("token")],
            PluginFault::Denied("hestia:kernel/secrets".into()),
        ),
    ] {
        let reply = call(interface, function, args).await;
        assert_eq!(reply.error, Some(refused), "{interface}.{function}");
    }
    let invalid = call("hestia:servers/server-read", "details", vec![]).await;
    assert!(
        matches!(invalid.error, Some(PluginFault::Invalid(_))),
        "{invalid:?}"
    );

    let unknown = client
        .session()
        .call::<client::proto::plugin::PluginUiCall>(&Default::default())
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&unknown),
            ErrorInfo::PluginNotFound { .. }
        ),
        "{unknown}"
    );

    let client = Arc::new(client);
    let calls: Vec<_> = (0..200)
        .map(|_| {
            let client = client.clone();
            tokio::spawn(async move {
                ui_call(&client, "panel", "hestia:kernel/app", "info", vec![]).await
            })
        })
        .collect();
    let (mut answered, mut busy) = (0, 0);
    for call in calls {
        match call.await.unwrap().error {
            None => answered += 1,
            Some(PluginFault::Busy) => busy += 1,
            other => panic!("{other:?}"),
        }
    }
    assert!(answered > 0 && busy > 0, "{answered} answered, {busy} busy");

    client
        .plugin()
        .disable("panel", false)
        .await
        .expect("plugin.disable");
    let off = ui_call(&client, "panel", "hestia:kernel/app", "info", vec![]).await;
    assert_eq!(
        off.error,
        Some(PluginFault::Denied("panel".into())),
        "a plugin that is off"
    );
}

async fn subscribe(client: &Client, interface: &str) -> String {
    use client::proto::plugin::{PluginUiSubscribe, PluginUiSubscribeParams};

    let reply = client
        .session()
        .call::<PluginUiSubscribe>(&PluginUiSubscribeParams {
            plugin: "panel".into(),
            interface: interface.into(),
        })
        .await
        .expect("plugin.ui.subscribe");
    assert_eq!(reply.error, None);
    reply.value.as_str().expect("a subscription id").to_owned()
}

async fn next_ui_event(events: &mut client::Listener) -> client::proto::plugin::PluginUiEvent {
    loop {
        let event = tokio::time::timeout(Duration::from_secs(10), events.recv())
            .await
            .expect("an event within the timeout")
            .expect("the stream is open");
        if event.topic == "plugin.ui.event" {
            return serde_json::from_value(event.payload).unwrap();
        }
    }
}

#[tokio::test]
async fn a_ui_subscription_hears_only_its_admitted_events_on_its_own_session_until_unsubscribed() {
    use client::proto::plugin::{PluginFault, PluginUiSubscribe, PluginUiSubscribeParams};
    use client::proto::plugin::{PluginUiUnsubscribe, PluginUiUnsubscribeParams};

    let home = temp_home();
    write_server(home.path(), "alpha", 41201);
    write_server(home.path(), "beta", 41202);
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    install_ui(
        &daemon,
        &client,
        "panel",
        None,
        ui_json(&[], &["hestia:servers/on-server-changed"]),
        Some(&["alpha"]),
    )
    .await;
    let other = Client::connect_to(&endpoint(&daemon.home)).await.unwrap();
    let mut bystander = other.session().listen_subscribed(None).await.unwrap();
    let mut events = client.session().listen(None);

    let refused = client
        .session()
        .call::<PluginUiSubscribe>(&PluginUiSubscribeParams {
            plugin: "panel".into(),
            interface: "hestia:instances/on-instance-changed".into(),
        })
        .await
        .unwrap();
    assert_eq!(
        refused.error,
        Some(PluginFault::Denied("instances:read".into())),
        "a topic whose permission is not granted is refused"
    );

    let first = subscribe(&client, "hestia:servers/on-server-changed").await;
    let shared = &client;
    let change = |server: &'static str, memory: &'static str| async move {
        shared
            .entry()
            .config_set(
                &EntryTarget::new(EntryKind::Server, server),
                "memory",
                memory,
            )
            .await
    };
    change("beta", "1G").await.expect("config.set");
    change("alpha", "1G").await.expect("config.set");
    let heard = next_ui_event(&mut events).await;
    assert_eq!(heard.subscription, first);
    assert_eq!(heard.plugin, "panel");
    assert_eq!(heard.interface, "hestia:servers/on-server-changed");
    assert_eq!(
        heard.event,
        serde_json::json!({ "server": "alpha" }),
        "an event about a server outside the scope is not delivered"
    );

    client
        .session()
        .call::<PluginUiUnsubscribe>(&PluginUiUnsubscribeParams { id: first.clone() })
        .await
        .unwrap();
    let second = subscribe(&client, "hestia:servers/on-server-changed").await;
    assert_ne!(first, second);
    change("alpha", "2G").await.expect("config.set");
    change("alpha", "3G").await.expect("config.set");
    for _ in 0..2 {
        assert_eq!(next_ui_event(&mut events).await.subscription, second);
    }

    other
        .config()
        .set("defaults.jvm-args", serde_json::json!("-Xmx1G"))
        .await
        .expect("config.set");
    let mut seen = Vec::new();
    loop {
        let event = tokio::time::timeout(Duration::from_secs(10), bystander.recv())
            .await
            .expect("an event within the timeout")
            .expect("the stream is open");
        let marker = event.topic == "changed" && event.payload["scope"] == "config";
        seen.push(event.topic);
        if marker {
            break;
        }
    }
    assert!(
        seen.len() > 1 && !seen.iter().any(|topic| topic == "plugin.ui.event"),
        "another session never hears it: {seen:?}"
    );

    let leaving = Client::connect_to(&endpoint(&daemon.home)).await.unwrap();
    subscribe(&leaving, "hestia:servers/on-server-changed").await;
    drop(leaving);
    let log = client.daemon().status().await.unwrap().log;
    let dropped = "UI subscriptions dropped with their connection";
    for _ in 0..200 {
        if std::fs::read_to_string(&log).is_ok_and(|text| text.contains(dropped)) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("a closed session's subscriptions were not dropped: no `{dropped}` in {log:?}");
}

#[tokio::test]
async fn a_ui_request_reaches_the_plugins_own_wasm_within_its_entries_and_a_plugin_without_one_is_unsupported(
) {
    use client::proto::plugin::{PluginFault, PluginUiRequest, PluginUiRequestParams};

    let home = temp_home();
    write_server(home.path(), "alpha", 41301);
    write_server(home.path(), "beta", 41302);
    let (daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    set_developer(&client, true).await;
    install_ui(
        &daemon,
        &client,
        "tour",
        Some("tour"),
        ui_json(&[], &[]),
        Some(&["alpha"]),
    )
    .await;
    install_ui(&daemon, &client, "panel", None, ui_json(&[], &[]), None).await;
    let shared = &client;
    let request = |plugin: &'static str, entry: Option<&'static str>, name: &'static str| async move {
        shared
            .session()
            .call::<PluginUiRequest>(&PluginUiRequestParams {
                plugin: plugin.into(),
                entry: entry.map(String::from),
                name: name.into(),
                args: "{}".into(),
                locale: None,
            })
            .await
    };

    let answered = request("tour", Some("alpha"), "list").await.unwrap();
    assert_eq!(answered.error, None);
    assert_eq!(answered.value, "alpha|list|{}");
    assert_eq!(
        request("tour", Some("beta"), "list").await.unwrap().error,
        Some(PluginFault::Denied("entries".into())),
        "an entry outside the plugin's scope"
    );
    assert!(matches!(
        request("tour", None, "fail").await.unwrap().error,
        Some(PluginFault::Invalid(_))
    ));
    assert_eq!(
        request("panel", None, "list").await.unwrap().error,
        Some(PluginFault::Unsupported),
        "no component, no request"
    );
    let bad_locale = client
        .session()
        .call::<PluginUiRequest>(&PluginUiRequestParams {
            plugin: "tour".into(),
            locale: Some("not a locale".into()),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(matches!(
        client::error_info(&bad_locale),
        ErrorInfo::MalformedRequest { .. }
    ));
}

#[tokio::test]
async fn a_ui_fetch_is_held_to_the_hosts_of_the_plugins_grant_and_to_the_network_policy() {
    use client::proto::plugin::{PluginFault, PluginUiFetch, PluginUiFetchParams};

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    install_ui_with(
        &daemon,
        &client,
        "granted",
        None,
        ui_json(&["wasi:http/outgoing-handler"], &[]),
        None,
        "[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\"]\n",
    )
    .await;
    install_ui(&daemon, &client, "bare", None, ui_json(&[], &[]), None).await;
    let fetch = |plugin: &'static str, method: &'static str, url: &'static str| {
        let client = &client;
        async move {
            client
                .session()
                .call::<PluginUiFetch>(&PluginUiFetchParams {
                    plugin: plugin.into(),
                    method: method.into(),
                    url: url.into(),
                    ..Default::default()
                })
                .await
                .expect("plugin.ui.fetch")
                .error
        }
    };

    for _ in 0..200 {
        if fetch("bare", "GET", "https://evil.example/f").await != Some(PluginFault::Offline) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let denied = Some(PluginFault::Denied("network:connect".into()));
    for (plugin, url) in [
        ("granted", "https://evil.example/f"),
        ("granted", "https://93.184.216.34/f"),
        ("granted", "https://127.0.0.1/f"),
        ("granted", "https://[::1]/f"),
        ("granted", "https://localhost/f"),
        ("granted", "http://127.0.0.1:9/f"),
        ("granted", "http://cdn.example.test/f"),
        ("granted", "https://user:pw@cdn.example.test/f"),
        ("bare", "https://cdn.example.test/f"),
    ] {
        assert_eq!(fetch(plugin, "GET", url).await, denied, "{plugin} {url}");
    }
    assert!(matches!(
        fetch("granted", "NOT A METHOD", "https://cdn.example.test/f").await,
        Some(PluginFault::Invalid(_))
    ));
    assert!(
        matches!(
            fetch("granted", "GET", "https://cdn.example.test/f").await,
            Some(PluginFault::Upstream(_))
        ),
        "a UI-only plugin that lists the interface passes the policy for a granted host"
    );

    client
        .config()
        .set("network.offline", serde_json::json!(true))
        .await
        .expect("config.set");
    for _ in 0..200 {
        if fetch("granted", "GET", "https://cdn.example.test/f").await == Some(PluginFault::Offline)
        {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("a UI fetch was not refused as offline after the network was pinned off");
}

#[tokio::test]
async fn an_image_a_plugin_draws_is_held_to_its_grant_and_its_own_package() {
    use client::proto::image::{ImageFetch, ImageFetchParams};
    use client::proto::plugin::{PluginUiBundle, PluginUiBundleParams};

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    let logo = png::png(64, 64);
    let assets = daemon.home.join("pkg-granted").join("assets");
    std::fs::create_dir_all(&assets).unwrap();
    std::fs::write(assets.join("logo.png"), &logo).unwrap();
    std::fs::write(assets.join("notes.txt"), "not an image").unwrap();
    install_ui_with(
        &daemon,
        &client,
        "granted",
        None,
        ui_json(&["wasi:http/outgoing-handler"], &[]),
        None,
        "[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\"]\n",
    )
    .await;
    install_ui(&daemon, &client, "bare", None, ui_json(&[], &[]), None).await;
    let mut digests = std::collections::HashMap::from([("", String::new())]);
    for plugin in ["granted", "bare"] {
        let bundle = client
            .session()
            .call::<PluginUiBundle>(&PluginUiBundleParams {
                plugin: plugin.into(),
                locale: None,
            })
            .await
            .expect("bundle");
        digests.insert(plugin, bundle.digest);
    }
    let digest = |plugin: &str| digests[plugin].clone();
    let draw = |plugin: &'static str, url: &'static str, asset: &'static str| {
        let (client, digest) = (&client, digest(plugin));
        async move {
            client
                .session()
                .call::<ImageFetch>(&ImageFetchParams {
                    plugin: plugin.into(),
                    url: url.into(),
                    asset: asset.into(),
                    digest: if asset.is_empty() {
                        String::new()
                    } else {
                        digest
                    },
                    ..Default::default()
                })
                .await
        }
    };
    let detail = |refused: client::IpcError| match client::error_info(&refused) {
        ErrorInfo::DownloadFailed { detail } => detail,
        other => panic!("expected a refused download, got {other:?}"),
    };

    for (plugin, url) in [
        ("granted", "https://evil.example/a.png"),
        ("granted", "https://93.184.216.34/a.png"),
        ("granted", "https://127.0.0.1/a.png"),
        ("granted", "http://cdn.example.test/a.png"),
        ("bare", "https://cdn.example.test/a.png"),
    ] {
        let refused = detail(draw(plugin, url, "").await.unwrap_err());
        assert!(refused.starts_with("image refused"), "{plugin} {url}");
    }

    let packaged = draw("granted", "", "assets/logo.png").await.expect("asset");
    assert_eq!(packaged.mime, "image/png");
    assert_eq!(
        packaged.bytes,
        base64::engine::general_purpose::STANDARD.encode(&logo)
    );
    let not_an_image = detail(draw("granted", "", "assets/notes.txt").await.unwrap_err());
    assert!(not_an_image.starts_with("image refused"), "{not_an_image}");
    for (plugin, asset) in [
        ("granted", "assets/missing.png"),
        ("bare", "assets/logo.png"),
    ] {
        let missing = draw(plugin, "", asset).await.unwrap_err();
        assert!(
            matches!(client::error_info(&missing), ErrorInfo::FileNotFound { .. }),
            "{plugin} {asset}: {missing}"
        );
    }
    let outside = draw("granted", "", "ui/main.js").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&outside),
            ErrorInfo::MalformedRequest { .. }
        ),
        "{outside}"
    );
    let stale = client
        .session()
        .call::<ImageFetch>(&ImageFetchParams {
            plugin: "granted".into(),
            asset: "assets/logo.png".into(),
            digest: "0".repeat(64),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(client::error_info(&stale), ErrorInfo::PluginChanged { .. }),
        "{stale}"
    );
    let undated = client
        .session()
        .call::<ImageFetch>(&ImageFetchParams {
            plugin: "granted".into(),
            asset: "assets/logo.png".into(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&undated),
            ErrorInfo::FieldRequired {
                field: client::proto::error::Field::Digest
            }
        ),
        "{undated}"
    );

    let both = draw(
        "granted",
        "https://cdn.example.test/a.png",
        "assets/logo.png",
    )
    .await
    .unwrap_err();
    assert!(
        matches!(
            client::error_info(&both),
            ErrorInfo::MutuallyExclusive { .. }
        ),
        "{both}"
    );
    let ownerless = draw("", "", "assets/logo.png").await.unwrap_err();
    assert!(
        matches!(
            client::error_info(&ownerless),
            ErrorInfo::FieldRequired { .. }
        ),
        "{ownerless}"
    );
    let open = client
        .session()
        .call::<ImageFetch>(&ImageFetchParams {
            plugin: "granted".into(),
            source: "modrinth".into(),
            url: "https://cdn.example.test/a.png".into(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(
            client::error_info(&open),
            ErrorInfo::MutuallyExclusive { .. }
        ),
        "{open}"
    );

    let (granted_digest, client) = (digest("granted"), Arc::new(client));
    let draws: Vec<_> = (0..40)
        .map(|n| {
            let (client, digest) = (client.clone(), granted_digest.clone());
            let (asset, url) = match n % 2 {
                0 => ("assets/logo.png", ""),
                _ => ("", "https://evil.example/a.png"),
            };
            tokio::spawn(async move {
                client
                    .session()
                    .call::<ImageFetch>(&ImageFetchParams {
                        plugin: "granted".into(),
                        url: url.into(),
                        asset: asset.into(),
                        digest: if asset.is_empty() {
                            String::new()
                        } else {
                            digest
                        },
                        ..Default::default()
                    })
                    .await
            })
        })
        .collect();
    for (n, outcome) in draws.into_iter().enumerate() {
        match (n % 2, outcome.await.unwrap()) {
            (0, Ok(_)) => {}
            (1, Err(error)) => assert!(
                matches!(client::error_info(&error), ErrorInfo::DownloadFailed { .. }),
                "a queued image is answered, not refused as busy: {error}"
            ),
            (_, other) => panic!("request {n}: {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_ui_console_line_reaches_the_plugin_log_only_in_developer_mode() {
    use client::proto::plugin::{ConsoleLevel, PluginUiConsole, PluginUiConsoleParams};

    let (daemon, client) = spawn_daemon().await;
    set_developer(&client, true).await;
    install_ui(&daemon, &client, "panel", None, ui_json(&[], &[]), None).await;
    let log = |text: &'static str| {
        let client = &client;
        async move {
            client
                .session()
                .call::<PluginUiConsole>(&PluginUiConsoleParams {
                    plugin: "panel".into(),
                    level: ConsoleLevel::Info,
                    text: text.into(),
                })
                .await
                .expect("plugin.ui.console");
        }
    };

    set_developer(&client, false).await;
    log("console-line-while-off").await;
    set_developer(&client, true).await;
    let written = daemon.home.join("logs").join("hestiad").join("latest.log");
    for _ in 0..200 {
        log("console-line-while-on").await;
        if std::fs::read_to_string(&written)
            .is_ok_and(|text| text.contains("console-line-while-on"))
        {
            let text = std::fs::read_to_string(&written).unwrap();
            assert!(!text.contains("console-line-while-off"));
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("a UI console line never reached the plugin log in developer mode");
}
