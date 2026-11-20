//! Hooks `before-launch` by asking to run the game through the program named in
//! `/data/wrapper`. It imports `programs` so that a manifest can grant it
//! `process:spawn`, which a wrapper needs.

#![no_main]

::hestia::wit_bindgen::generate!({
    path: ["../../../sdk/wit/kernel", "../../src/api/instances/wit"],
    inline: "package test:wrapper; world wrapper { export hestia:instances/before-launch@0.1.0; import hestia:kernel/programs@0.1.0; }",
    world: "test:wrapper/wrapper",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});

use crate::exports::hestia::instances::before_launch;
use crate::hestia::instances::types::{Adjustment, Verdict};
use crate::hestia::kernel::programs;
use crate::hestia::kernel::types::PluginError;

struct Wrapper;

impl before_launch::Guest for Wrapper {
    fn check(instance: String) -> Result<Verdict, PluginError> {
        if instance == "run" {
            let _ = programs::run("unused", &[]);
        }
        Ok(Verdict::Proceed(Adjustment {
            jvm: Vec::new(),
            wrapper: std::fs::read_to_string("/data/wrapper").ok(),
        }))
    }
}

export!(Wrapper);
