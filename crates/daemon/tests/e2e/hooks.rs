use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use client::proto::content::{ContentAddItem, ContentAddSpec, ContentKind};
use client::proto::entry::ProcessState;
use client::proto::error::{EntryKind, EntryTarget, ErrorInfo};

use crate::fixtures::service::service_guest;
use crate::fixtures::{install_watcher, run_of, set_developer, write_server, write_server_of};
use crate::harness::{next_event, spawn_daemon, spawn_daemon_at, temp_home};

#[tokio::test]
async fn an_instance_change_is_heard_for_an_edit_and_a_job_and_never_for_an_export_or_a_removed_one(
) {
    use client::proto::game::InstanceProfile;
    use client::proto::instance::ExportFormat;
    use client::proto::plugin::{Choice, EntryScope};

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
    let noted = host::sandbox_root(&daemon.home).join("ann").join("changed");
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
        let event = next_event(&mut notices_rx).await;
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
        let event = next_event(&mut notices).await;
        if event.topic == "plugin.notice" {
            break event.payload["message"].as_str().unwrap().to_owned();
        }
    };
    assert_eq!(
        heard, "noted:changed alpha",
        "an event about a server outside the scope is not delivered, one inside it is"
    );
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
            let event = next_event(&mut notices).await;
            if event.topic == "process.exit" && event.payload["id"] == exited {
                break;
            }
            hear(&mut heard, &event);
        }
    }
    while heard.last().map(String::as_str) != Some("noted:stopped ok false None") {
        hear(&mut heard, &next_event(&mut notices).await);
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
    use client::proto::game::ProvisionPhase;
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
