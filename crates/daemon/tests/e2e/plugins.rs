use std::time::Duration;

use base64::Engine as _;
use client::proto::error::ErrorInfo;

use crate::fixtures::service::service_guest;
use crate::fixtures::{
    install_tour, install_tour_with, install_watcher, install_watcher_with_icon, png, run_of,
    set_developer, write_server,
};
use crate::harness::{next_event, spawn_daemon, spawn_daemon_at, temp_home, Daemon};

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
        let event = next_event(&mut events).await;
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
            let event = next_event(&mut waiting).await;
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
