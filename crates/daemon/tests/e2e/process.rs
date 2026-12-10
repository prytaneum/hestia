use std::time::Duration;

use client::proto::entry::{ProcessSpec, ProcessState};
use client::ProcessEvent;

use crate::harness::{
    eventually, repeating, shell, spawn_daemon, spawn_daemon_at, state_of, temp_home,
};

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
    eventually("an adopted process should still be stoppable", async || {
        state_of(&client, "e2e-survivor").await == ProcessState::Killed
    })
    .await;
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
    eventually(
        "stop --all should take the workload down with the daemon",
        async || !pid_alive(started.pid),
    )
    .await;
}
