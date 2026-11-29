//! An id names directories on every platform, so it is held to the narrowest form that is
//! safe everywhere.

const MAX_BYTES: usize = 64;

// The first four are names Windows reserves in any directory, with or without an extension; the
// others are the plugin manager's routes under `/plugins/`, where a plugin's own pages also live
// (the test below ties them to `frontend/src/routes/_app/plugins/`).
const RESERVED: [&str; 8] = [
    "con",
    "nul",
    "aux",
    "prn",
    "installed",
    "catalogue",
    "updates",
    "repositories",
];

/// Lowercase ASCII letters, digits and `-`, starting with a letter or digit, at most 64 bytes,
/// and not a name Windows reserves (`con`, `com1`, `lpt9`, ...) or a route of the plugin manager.
pub fn is_valid(id: &str) -> bool {
    let shape = (1..=MAX_BYTES).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-');
    shape && !reserved(id)
}

fn reserved(id: &str) -> bool {
    let numbered = |prefix: &str| {
        id.strip_prefix(prefix)
            .is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
    };
    RESERVED.contains(&id) || numbered("com") || numbered("lpt")
}

#[cfg(test)]
mod tests {
    use super::is_valid;

    #[test]
    fn an_id_is_safe_as_a_directory_on_every_platform() {
        for id in ["tidy", "world-edit", "a1"] {
            assert!(is_valid(id), "{id}");
        }
        for id in [
            "",
            "-x",
            "Tidy",
            "a.b",
            "../x",
            "a/b",
            "a b",
            "con",
            "nul",
            "com1",
            "lpt9",
            "installed",
            "catalogue",
            "updates",
            "repositories",
            &"a".repeat(65),
        ] {
            assert!(!is_valid(id), "{id}");
        }
    }

    #[test]
    fn no_plugin_manager_route_is_a_valid_plugin_id() {
        let routes = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../frontend/src/routes/_app/plugins");
        let segments: Vec<String> = std::fs::read_dir(&routes)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .map(|name| name.strip_suffix(".tsx").unwrap_or(&name).to_owned())
            .filter(|segment| segment != "index" && !segment.starts_with('$'))
            .collect();
        assert!(!segments.is_empty(), "no routes under {}", routes.display());
        for segment in segments {
            assert!(
                !is_valid(&segment),
                "'{segment}' is a plugin manager route, so it must be in RESERVED"
            );
        }
    }
}
