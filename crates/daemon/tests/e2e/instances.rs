use std::time::Duration;

use client::proto::game::InstanceProfile;
use serde_json::json;

use crate::harness::{next_event, spawn_daemon_at, temp_home};

#[tokio::test]
async fn a_server_list_write_by_name_is_published_under_the_instance_id() {
    let home = temp_home();
    let id = {
        let engine = engine::Engine::new(Some(home.path()));
        let instances = engine.instances();
        let record = instances
            .create(
                "My Pack",
                InstanceProfile {
                    flavor: "vanilla".into(),
                    game_version: "1.21".into(),
                    ..InstanceProfile::default()
                },
            )
            .unwrap();
        std::fs::create_dir_all(instances.data_dir(&record)).unwrap();
        record.id
    };
    std::fs::write(
        home.path().join("accounts.json"),
        json!({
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
    let (_daemon, client) = spawn_daemon_at(home.path().to_path_buf(), Some(home)).await;
    let mut events = client.session().listen(None);
    client
        .session()
        .call::<client::proto::wire::EventsSubscribe>(&Default::default())
        .await
        .expect("events.subscribe");

    for (channel, mut params) in [
        (
            "instance.server.edit",
            json!({ "name": "Home", "address": "home.example.test" }),
        ),
        (
            "instance.server.edit",
            json!({ "name": "Away", "address": "away.example.test" }),
        ),
        (
            "instance.servers.arrange",
            json!({ "order": ["Away", "Home"] }),
        ),
        ("instance.server.remove", json!({ "server": "Home" })),
    ] {
        params["instance"] = json!("nothing-here");
        let refused = client
            .session()
            .call_raw(channel, params.clone(), Duration::from_secs(10))
            .await
            .expect(channel);
        assert_eq!(
            refused.error.expect(channel)["kind"],
            "entry_not_found",
            "{channel}"
        );

        params["instance"] = json!("My Pack");
        let written = client
            .session()
            .call_raw(channel, params, Duration::from_secs(10))
            .await
            .expect(channel);
        assert_eq!(written.error, None, "{channel}");
        let event = next_event(&mut events).await;
        assert_eq!(event.topic, "changed");
        assert_eq!(
            event.payload,
            json!({ "scope": "entries", "ids": [id] }),
            "{channel}"
        );
    }
}
