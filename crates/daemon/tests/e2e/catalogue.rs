use base64::Engine as _;
use client::proto::error::ErrorInfo;
use client::Client;

use crate::fixtures::png;
use crate::fixtures::publisher::{sign, Publisher};
use crate::fixtures::service::service_guest;
use crate::harness::{eventually, next_event, spawn_daemon, spawn_daemon_at, temp_home, Daemon};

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
        let data = host::sandbox_root(&daemon.home).join("quiet");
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
    eventually("the plugin is restored", async || {
        let plugins = client.plugin().list().await.expect("plugin.list");
        plugins
            .iter()
            .any(|p| p.id == id && p.state == client::proto::plugin::PluginState::Enabled)
    })
    .await;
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
        let event = next_event(events).await;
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
        .call::<client::proto::wire::EventsSubscribe>(&Default::default())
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
        .call::<client::proto::wire::EventsSubscribe>(&Default::default())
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
        .call::<client::proto::wire::EventsSubscribe>(&Default::default())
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
    eventually("a trap-limit disable clears them", async || {
        client.plugin().badges().await.unwrap().is_empty()
    })
    .await;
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

async fn listing_icon(
    client: &Client,
    plugin: &str,
) -> Result<client::proto::daemon::ImageFetchResult, client::IpcError> {
    client
        .session()
        .call::<client::proto::daemon::ImageFetch>(&client::proto::daemon::ImageFetchParams {
            repository: "main".into(),
            plugin: plugin.into(),
            ..Default::default()
        })
        .await
}

#[tokio::test]
async fn a_listing_icon_is_held_to_its_index_and_served_from_the_cache_offline_and_after_a_restart()
{
    use client::proto::daemon::{ImageFetch, ImageFetchParams};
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
