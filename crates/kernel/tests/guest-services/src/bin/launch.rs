//! Hears the events of `hestia:instances` by noting them in `/data/launched`,
//! `/data/exited` and `/data/changed` (and as a notice each), and hooks `before-launch`: the instance
//! it is asked about says what it adjusts. `ok` sets `-Xmx4G`, `ungranted`
//! `-Xss1M`, `value` `-Xmx999G`, `both` the first two, `twice` `-Xmx` twice, `wrap` asks to run through the
//! program named in `/data/wrapper`, and `veto` stops the launch.

#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/instances/wit"],
    world: "hestia:instances/listener",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use std::io::Write;

use crate::exports::hestia::instances::{
    before_launch, on_instance_changed, on_instance_exited, on_instance_launched,
};
use crate::hestia::instances::types::{Adjustment, JvmSetting, Verdict};
use crate::hestia::kernel::types::PluginError;

struct Launch;

fn note(file: &str, line: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("/data/{file}"))
        .expect("open the note");
    writeln!(file, "{line}").expect("write the note");
    let _ = ::hestia::notify::notify(::hestia::notify::Level::Info, &format!("noted:{line}"));
}

fn setting(name: &str, value: &str) -> JvmSetting {
    JvmSetting {
        name: name.into(),
        value: Some(value.into()),
    }
}

impl before_launch::Guest for Launch {
    fn check(instance: String) -> Result<Verdict, PluginError> {
        let mut adjustment = Adjustment {
            jvm: Vec::new(),
            wrapper: None,
        };
        match instance.as_str() {
            "ok" => adjustment.jvm.push(setting("-Xmx", "4G")),
            "ungranted" => adjustment.jvm.push(setting("-Xss", "1M")),
            "value" => adjustment.jvm.push(setting("-Xmx", "999G")),
            "both" => adjustment
                .jvm
                .extend([setting("-Xmx", "4G"), setting("-Xss", "1M")]),
            "twice" => adjustment
                .jvm
                .extend([setting("-Xmx", "4G"), setting("-Xmx", "2G")]),
            "wrap" => adjustment.wrapper = std::fs::read_to_string("/data/wrapper").ok(),
            "veto" => {
                return Ok(Verdict::Veto(format!(
                    "not\ttonight{}",
                    "!".repeat(300)
                )))
            }
            _ => {}
        }
        Ok(Verdict::Proceed(adjustment))
    }
}

impl on_instance_launched::Guest for Launch {
    fn handle(event: on_instance_launched::Launched) -> Result<(), PluginError> {
        note("launched", &format!("{}:{}", event.instance, event.session));
        Ok(())
    }
}

impl on_instance_exited::Guest for Launch {
    fn handle(event: on_instance_exited::Exited) -> Result<(), PluginError> {
        note("exited", &format!("{}:{}", event.instance, event.played_seconds));
        Ok(())
    }
}

impl on_instance_changed::Guest for Launch {
    fn handle(event: on_instance_changed::Changed) -> Result<(), PluginError> {
        note("changed", &event.instance);
        Ok(())
    }
}

export!(Launch);
