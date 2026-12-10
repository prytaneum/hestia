use std::sync::Arc;

use base64::Engine as _;
use client::proto::error::{EntryKind, EntryTarget, ErrorInfo};
use client::Client;

use crate::fixtures::service::service_guest;
use crate::fixtures::{install_tour_with, png, set_developer, write_server};
use crate::harness::{
    endpoint, eventually, next_event, spawn_daemon, spawn_daemon_at, temp_home, Daemon,
};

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
        let data = host::sandbox_root(&daemon.home).join(id);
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
        let event = next_event(events).await;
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
        let event = next_event(&mut bystander).await;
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
    eventually(
        "a closed session's subscriptions are dropped and logged",
        async || std::fs::read_to_string(&log).is_ok_and(|text| text.contains(dropped)),
    )
    .await;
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

    eventually("the network is first seen as online", async || {
        fetch("bare", "GET", "https://evil.example/f").await != Some(PluginFault::Offline)
    })
    .await;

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
    eventually(
        "a UI fetch is refused as offline once the network is pinned off",
        async || {
            fetch("granted", "GET", "https://cdn.example.test/f").await
                == Some(PluginFault::Offline)
        },
    )
    .await;
}

#[tokio::test]
async fn an_image_a_plugin_draws_is_held_to_its_grant_and_its_own_package() {
    use client::proto::daemon::{ImageFetch, ImageFetchParams};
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
    eventually(
        "a UI console line reaches the plugin log in developer mode",
        async || {
            log("console-line-while-on").await;
            std::fs::read_to_string(&written)
                .is_ok_and(|text| text.contains("console-line-while-on"))
        },
    )
    .await;
    let text = std::fs::read_to_string(&written).unwrap();
    assert!(!text.contains("console-line-while-off"));
}
