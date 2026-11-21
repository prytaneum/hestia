#[allow(dead_code)]
#[path = "../../../engine/tests/fixture/mod.rs"]
mod fixture;

use std::sync::atomic::Ordering;
use std::sync::Arc;

use engine::{Cancel, EntryRef, Job};
use ipc::protocol::Request;
use proto::content::{ContentAddItem, ContentAddSpec, ContentKind};
use proto::job::{JobEvent, JobState};
use proto::minecraft::ProvisionProgress;
use serde_json::{json, Value};
use tokio::sync::mpsc::unbounded_channel;

use super::{CallContext, Caller, Changed, Runtime};

const CONTENT: &str = proto::naming::CONTENT_PLUGIN;

struct Setup {
    runtime: Arc<Runtime>,
    instance: String,
    home: tempfile::TempDir,
    lookups: Arc<std::sync::atomic::AtomicUsize>,
    _files: fixture::Files,
}

async fn setup(auto_update: bool) -> Setup {
    let home = tempfile::tempdir().unwrap();
    let files = fixture::Files::serve().await;
    let older = fixture::version("sodium", &files, "1.21", &[]);
    let mut newer = fixture::version("sodium", &files, "1.21", &[]);
    newer.id = "sodium-2".into();
    newer.files[0].artifact.filename = "sodium-2.jar".into();
    let lookups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let source = fixture::Source {
        projects: vec![fixture::project("sodium", ContentKind::Mod)],
        versions: vec![newer, older.clone()],
        lookups: lookups.clone(),
        ..Default::default()
    };
    let engine = fixture::engine(
        home.path(),
        vec![fixture::Flavor::serving("fabric", &files)],
        vec![source],
    );
    fixture::java_runtime(home.path(), 21);
    let java = home.path().join("java/fixture-21/bin/java");
    std::fs::set_permissions(&java, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    fixture::account(home.path(), "player");
    let record = engine
        .create_instance("modded", "fabric", "1.21", None, &[])
        .await
        .unwrap();
    let (cancel, report) = (Cancel::new(), |_: &ProvisionProgress| {});
    engine
        .add_entry_content(
            EntryRef::Instance(&record.id),
            &ContentAddSpec {
                kind: ContentKind::Mod,
                items: vec![ContentAddItem {
                    project: "sodium".into(),
                    version: older.id,
                    ..ContentAddItem::default()
                }],
                ..ContentAddSpec::default()
            },
            &Job::new(&report, &cancel),
        )
        .await
        .unwrap();
    engine
        .config()
        .set("content.auto-update", json!(auto_update))
        .unwrap();
    let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
    Setup {
        runtime,
        instance: record.id,
        home,
        lookups,
        _files: files,
    }
}

#[tokio::test]
async fn an_update_check_asks_upstream_only_while_content_is_on() {
    let s = setup(false).await;
    let before = s.lookups.load(Ordering::SeqCst);

    s.runtime.plugins().disable(CONTENT, false).await.unwrap();
    s.runtime.check_updates().await;
    assert_eq!(s.lookups.load(Ordering::SeqCst), before, "content is off");

    s.runtime.plugins().enable(CONTENT).await.unwrap();
    s.runtime.check_updates().await;
    assert!(s.lookups.load(Ordering::SeqCst) > before, "content is on");
}

#[tokio::test]
async fn a_plugin_that_reads_updates_never_starts_one_but_a_person_checking_does() {
    let s = setup(true).await;
    let engine = s.runtime.engine();
    let profile = proto::profile::ServerProfile {
        flavor: "fabric".into(),
        game_version: "1.21".into(),
        ..Default::default()
    };
    let server = engine
        .servers()
        .create("smp", Default::default(), profile, None)
        .unwrap();
    engine.servers().mark_ready(&server.id).unwrap();
    let (cancel, report) = (Cancel::new(), |_: &ProvisionProgress| {});
    engine
        .add_entry_content(
            EntryRef::Server(&server.id),
            &ContentAddSpec {
                kind: ContentKind::Mod,
                items: vec![ContentAddItem {
                    project: "sodium".into(),
                    version: "sodium-1".into(),
                    ..ContentAddItem::default()
                }],
                ..ContentAddSpec::default()
            },
            &Job::new(&report, &cancel),
        )
        .await
        .unwrap();

    let reader = kernel::Chain::default().enter("reader").unwrap();
    for (caller, started) in [(Caller::Plugin(reader), 0), (Caller::Client, 1)] {
        let (out, _) = unbounded_channel();
        let call = CallContext {
            runtime: s.runtime.clone(),
            conn_id: 0,
            out,
            caller,
            changed: Changed::default(),
            pinned: Default::default(),
        };
        let checked = crate::services::make_router()
            .route(
                Request::new(
                    "server.content.check_updates",
                    json!({
                        "target": { "kind": "server", "entry": server.id },
                        "kind": "mod",
                        "refresh": true,
                    }),
                    None,
                ),
                call,
            )
            .await;
        assert!(checked.error.is_none(), "{:?}", checked.error);
        assert_eq!(
            s.runtime.jobs().list().len(),
            started,
            "a read never writes; only a person's check applies an automatic update"
        );
    }
}

#[tokio::test]
async fn a_launch_updates_content_only_while_content_is_on_and_always_deploys_what_is_installed() {
    for (content_on, jar) in [(false, "sodium.jar"), (true, "sodium-2.jar")] {
        let s = setup(true).await;
        if !content_on {
            s.runtime.plugins().disable(CONTENT, false).await.unwrap();
        }
        let (events, mut arrived) = unbounded_channel::<Value>();
        s.runtime.hub().listen(
            "gating",
            Arc::new(move |topic: &str, payload: &Value| {
                if topic == proto::job::TOPIC {
                    let _ = events.send(payload.clone());
                }
            }),
        );

        let (out, _) = unbounded_channel();
        let call = CallContext {
            runtime: s.runtime.clone(),
            conn_id: 0,
            out,
            caller: Caller::Client,
            changed: Changed::default(),
            pinned: Default::default(),
        };
        let started = crate::services::make_router()
            .route(
                Request::new("instance.launch", json!({ "instance": s.instance }), None),
                call,
            )
            .await;
        assert!(started.error.is_none(), "{:?}", started.error);
        let job = started.payload["id"].as_str().unwrap().to_owned();

        loop {
            let event = arrived.recv().await.unwrap();
            if event["id"] != job.as_str() {
                continue;
            }
            match serde_json::from_value::<JobEvent<Value, Value>>(event)
                .unwrap()
                .state
            {
                JobState::Progress(_) => {}
                JobState::Done(_) => break,
                other => panic!("the launch did not finish: {other:?}"),
            }
        }

        let mods = s.home.path().join("instances/modded/mods");
        assert!(mods.join(jar).is_file(), "content on={content_on}: {jar}");
        let (items, _) = s
            .runtime
            .engine()
            .entry_content(EntryRef::Instance(&s.instance), ContentKind::Mod)
            .unwrap();
        let expected = if content_on { "sodium-2" } else { "sodium-1" };
        assert_eq!(items[0].version_id, expected, "content on={content_on}");
    }
}
