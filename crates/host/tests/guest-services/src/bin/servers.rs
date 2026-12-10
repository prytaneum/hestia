#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/servers/wit"],
    inline: "package test:servers; world guest { include hestia:servers/full@0.1.0; export hestia:kernel/commands@0.1.0; }",
    world: "test:servers/guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use std::io::Write;

use crate::exports::hestia::kernel::commands;
use crate::exports::hestia::servers::before_server_start::{self, Verdict};
use crate::exports::hestia::servers::{
    on_server_changed, on_server_ready, on_server_started, on_server_stopped,
};
use crate::hestia::kernel::types::PluginError;
use crate::hestia::servers::types::{JvmSetting, Task, TaskAction};
use crate::hestia::servers::{
    server_backup, server_console, server_files, server_files_read, server_manage, server_read,
    server_restore, server_tasks,
};

struct Servers;

fn target() -> String {
    std::fs::read_to_string("/data/target").map_or_else(|_| "smp".into(), |name| name.trim().into())
}

fn task(action: TaskAction) -> Task {
    Task {
        id: String::new(),
        action,
        command: "say hi".into(),
        schedule: "1h".into(),
        enabled: true,
        retention: None,
        last_run_unix: 0,
    }
}

fn answered<T>(result: Result<T, PluginError>) -> String {
    match result {
        Ok(_) => "ok".into(),
        Err(PluginError::Denied(permission)) => format!("denied {permission}"),
        Err(other) => format!("other {other:?}"),
    }
}

fn touch_files(path: &str) -> String {
    let read = answered(server_files_read::read("smp", path));
    let written = answered(server_files::write("smp", path, "x"));
    format!("read {read}; write {written}")
}

fn note(line: String) -> Result<(), PluginError> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("/data/heard")
        .map_err(|e| PluginError::Other(e.to_string()))?;
    writeln!(file, "{line}").map_err(|e| PluginError::Other(e.to_string()))?;
    let _ = ::hestia::notify::notify(::hestia::notify::Level::Info, &format!("noted:{line}"));
    Ok(())
}

impl commands::Guest for Servers {
    fn run(command: String, _args: String) -> Result<(), PluginError> {
        let result = match command.as_str() {
            "save-command-task" => answered(server_tasks::save("smp", &task(TaskAction::Command))),
            "save-restart-task" => answered(server_tasks::save("smp", &task(TaskAction::Restart))),
            "save-backup-task" => answered(server_tasks::save("smp", &task(TaskAction::Backup))),
            "status" => answered(server_read::status(&target())),
            "backup" => answered(server_backup::create("smp")),
            "restore" => answered(server_restore::restore("smp", "b1")),
            "say" => answered(server_console::command("smp", "list")),
            "update" => answered(server_manage::change_version(
                &target(),
                "1.21",
                None,
                false,
                true,
            )),
            "files-ok" => touch_files("/mods//x.cfg"),
            "files-outside" => touch_files("world/level.dat"),
            "files-escape" => touch_files("mods/../world/level.dat"),
            "files-secret" => touch_files("mods/Server.Properties"),
            other => return Err(PluginError::Invalid(other.to_owned())),
        };
        std::fs::write(format!("/data/{command}"), result)
            .map_err(|e| PluginError::Other(e.to_string()))
    }
}

fn setting(name: &str, value: Option<&str>) -> JvmSetting {
    JvmSetting {
        name: name.into(),
        value: value.map(str::to_owned),
    }
}

impl before_server_start::Guest for Servers {
    fn check(server: String, _so_far: Vec<JvmSetting>) -> Result<Verdict, PluginError> {
        Ok(match server.as_str() {
            "ok" => Verdict::Proceed(vec![setting("-Xmx", Some("4G"))]),
            "pause" => Verdict::Proceed(vec![setting("-XX:MaxGCPauseMillis", Some("200"))]),
            "veto" => Verdict::Veto("no".into()),
            "outside" => Verdict::Proceed(vec![setting("-Xms", Some("1G"))]),
            "agent" => Verdict::Proceed(vec![setting("-javaagent", Some("x.jar"))]),
            "value" => Verdict::Proceed(vec![setting("-Xmx", Some("999G"))]),
            _ => Verdict::Proceed(Vec::new()),
        })
    }
}

impl on_server_started::Guest for Servers {
    fn handle(event: on_server_started::Started) -> Result<(), PluginError> {
        note(format!("started {}", event.server))
    }
}

impl on_server_ready::Guest for Servers {
    fn handle(event: on_server_ready::Ready) -> Result<(), PluginError> {
        note(format!("ready {}", event.server))
    }
}

impl on_server_stopped::Guest for Servers {
    fn handle(event: on_server_stopped::Stopped) -> Result<(), PluginError> {
        note(format!(
            "stopped {} {} {:?}",
            event.server, event.success, event.exit_code
        ))
    }
}

impl on_server_changed::Guest for Servers {
    fn handle(event: on_server_changed::Changed) -> Result<(), PluginError> {
        note(format!("changed {}", event.server))
    }
}

export!(Servers);
