use std::path::Path;

use super::candidates::{Candidates, children};

const SYSTEM_ROOTS: &[&str] = &["/Library/Java/JavaVirtualMachines"];
const HOMEBREW_PREFIXES: &[&str] = &["/opt/homebrew/opt", "/usr/local/opt"];

pub(super) fn add(candidates: &mut Candidates, home: Option<&Path>) {
    for root in SYSTEM_ROOTS {
        candidates.root(root);
    }
    for prefix in HOMEBREW_PREFIXES {
        for formula in children(Path::new(prefix)) {
            if formula
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("openjdk"))
            {
                candidates.home(formula.join("libexec/openjdk.jdk"));
            }
        }
    }
    if let Some(home) = home {
        candidates.root(home.join("Library/Java/JavaVirtualMachines"));
        candidates.minecraft_runtime(home.join("Library/Application Support/minecraft/runtime"));
    }
}
