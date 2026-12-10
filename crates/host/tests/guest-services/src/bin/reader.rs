//! Calls `hestia:instances` for the command it is handed through `before-launch`
//! (`verb` or `verb:instance`) and answers what came of it as the veto reason:
//! `ok:<what it got>`, or `denied:<permission>`.

#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/instances/wit"],
    inline: "package test:reader; world reader { include hestia:instances/host@0.1.0; export hestia:instances/before-launch@0.1.0; }",
    world: "test:reader/reader",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::instances::before_launch;
use crate::hestia::instances::types::Verdict;
use crate::hestia::instances::{instance_launch, instance_manage, instance_read};
use crate::hestia::kernel::types::PluginError;

struct Reader;

fn said<T>(result: Result<T, PluginError>, what: impl FnOnce(T) -> String) -> String {
    match result {
        Ok(got) => format!("ok:{}", what(got)),
        Err(PluginError::Denied(permission)) => format!("denied:{permission}"),
        Err(other) => format!("{other:?}"),
    }
}

impl before_launch::Guest for Reader {
    fn check(command: String) -> Result<Verdict, PluginError> {
        let (verb, instance) = command.split_once(':').unwrap_or((command.as_str(), ""));
        let answer = match verb {
            "list" => said(instance_read::list(), |all| {
                all.into_iter().map(|i| i.id).collect::<Vec<_>>().join(",")
            }),
            "info" => said(instance_read::info(instance), |i| i.id),
            "worlds" => said(instance_read::worlds(instance), |w| w.len().to_string()),
            "servers" => said(instance_read::servers(instance), |s| s.len().to_string()),
            "screenshots" => said(instance_read::screenshots(instance), |s| s.len().to_string()),
            "create" => said(
                instance_manage::create(instance, "vanilla", "1.21", None),
                |i| i.id,
            ),
            "rename" => said(instance_manage::rename(instance, "renamed"), |id| id),
            "remove" => said(instance_manage::remove(instance), |()| String::new()),
            "config-get" => said(instance_manage::config_get(instance, "k"), |v| v),
            "config-set" => said(instance_manage::config_set(instance, "k", "v"), |()| {
                String::new()
            }),
            "update" => said(
                instance_manage::update(instance, "1.21", None, false),
                |i| i.id,
            ),
            "launch" => said(instance_launch::launch(instance, None, false), |s| {
                s.process_id
            }),
            "stop" => said(instance_launch::stop(instance, None), |()| String::new()),
            _ => "unknown".to_owned(),
        };
        Ok(Verdict::Veto(answer))
    }
}

export!(Reader);
