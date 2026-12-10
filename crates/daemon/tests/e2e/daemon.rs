use std::sync::{Arc, Mutex};

use client::proto::entry::ProcessState;

use crate::harness::{eventually, next_event, repeating, shell, spawn_daemon, state_of};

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

    eventually("buffered logs should hold output", async || {
        let logs = client
            .process()
            .logs(&started.id, None)
            .await
            .expect("process.logs");
        logs.iter().any(|l| l.line == "tick")
    })
    .await;
    assert_eq!(state_of(&client, &started.id).await, ProcessState::Running);

    client
        .process()
        .stop(&started.id)
        .await
        .expect("process.stop");
    eventually("the process should report Killed after stop", async || {
        state_of(&client, &started.id).await == ProcessState::Killed
    })
    .await;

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

/// A client that did not make the call hears of it on `changed`, and a read says
/// nothing.
#[tokio::test]
async fn a_successful_mutation_publishes_what_it_changed() {
    let (daemon, client) = spawn_daemon().await;
    let mut events = client.session().listen(None);
    client
        .session()
        .call::<client::proto::wire::EventsSubscribe>(&Default::default())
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

    let event = next_event(&mut events).await;
    assert_eq!(event.topic, "changed");
    assert_eq!(
        event.payload,
        serde_json::json!({ "scope": "config", "ids": [] })
    );

    client.daemon().stop(true).await.expect("daemon.stop");
    drop(daemon);
}
