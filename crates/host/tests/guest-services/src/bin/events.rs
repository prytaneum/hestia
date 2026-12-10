#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/probe/wit"],
    world: "hestia:probe/listener",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use std::io::Write;

use crate::exports::hestia::probe::before_echo::{self, Verdict};
use crate::exports::hestia::probe::{on_echoed, on_entry_opened};
use crate::hestia::kernel::types::PluginError;

struct Events;

fn note(file: &str, line: &str) -> Result<(), PluginError> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("/data/{file}"))
        .map_err(|e| PluginError::Other(e.to_string()))?;
    writeln!(file, "{line}").map_err(|e| PluginError::Other(e.to_string()))
}

impl on_entry_opened::Guest for Events {
    fn handle(entry: String) -> Result<(), PluginError> {
        note("heard", &entry)
    }
}

impl on_echoed::Guest for Events {
    fn handle(text: String) -> Result<(), PluginError> {
        note("heard-echoed", &text)
    }
}

impl before_echo::Guest for Events {
    fn check(text: String) -> Result<Verdict, PluginError> {
        match text.as_str() {
            "fail" => Err(PluginError::Failed("asked to".into())),
            "trap" => panic!("asked to"),
            _ if text.ends_with('!') => Ok(Verdict::Veto("no shouting".into())),
            _ => Ok(Verdict::Proceed(format!("{text}!"))),
        }
    }
}

export!(Events);
