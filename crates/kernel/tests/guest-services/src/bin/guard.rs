#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/content/wit"],
    inline: "package test:guard; world guest { include hestia:content/guard-plugin@0.1.0; include hestia:content/listener-plugin@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use std::io::Write;

use crate::exports::hestia::content::before_content_install::{self, Request, Verdict};
use crate::exports::hestia::content::on_content_changed;
use crate::hestia::content::types::Entry;
use crate::hestia::kernel::types::PluginError;

struct Guard;

impl before_content_install::Guest for Guard {
    fn check(request: Request) -> Result<Verdict, PluginError> {
        for item in &request.items {
            match item.project.as_str() {
                "evil" => return Ok(Verdict::Veto("no evil".into())),
                "risky" => return Ok(Verdict::Warn("risky".into())),
                "fail" => return Err(PluginError::Failed("asked to".into())),
                _ => {}
            }
        }
        Ok(Verdict::Proceed)
    }
}

impl on_content_changed::Guest for Guard {
    fn handle(entry: Entry) -> Result<(), PluginError> {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("/data/changed")
            .map_err(|e| PluginError::Other(e.to_string()))?;
        writeln!(file, "{}", entry.id).map_err(|e| PluginError::Other(e.to_string()))
    }
}

export!(Guard);
