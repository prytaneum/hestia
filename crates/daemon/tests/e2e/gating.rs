use std::time::Duration;

use client::proto::content::{ContentAddItem, ContentAddSpec, ContentKind};
use client::proto::error::{EntryKind, EntryTarget, ErrorInfo};
use client::Client;

use crate::harness::{spawn_daemon, spawn_daemon_at, temp_home};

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
