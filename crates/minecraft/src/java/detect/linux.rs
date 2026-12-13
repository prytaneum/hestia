use std::path::Path;

use super::candidates::Candidates;

const SYSTEM_ROOTS: &[&str] = &[
    "/usr/lib/jvm",
    "/usr/lib64/jvm",
    "/usr/lib32/jvm",
    "/usr/java",
    "/opt/java",
    "/opt/jdk",
    "/opt/jdks",
];

pub(super) fn add(candidates: &mut Candidates, home: Option<&Path>) {
    for root in SYSTEM_ROOTS {
        candidates.root(root);
    }
    if let Some(home) = home {
        candidates.minecraft_runtime(home.join(".minecraft/runtime"));
    }
}
