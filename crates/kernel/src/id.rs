//! An id names directories on every platform, so it is held to the narrowest form that is
//! safe everywhere.

const MAX_BYTES: usize = 64;

const RESERVED: [&str; 4] = ["con", "nul", "aux", "prn"];

// Plugin manager routes under `/plugins/`, which plugin pages share.
const ROUTES: [&str; 4] = ["installed", "catalogue", "updates", "repositories"];

/// Lowercase ASCII letters, digits and `-`, starting with a letter or digit, at most 64 bytes,
/// and not a name Windows reserves (`con`, `com1`, `lpt9`, ...).
pub fn is_valid(id: &str) -> bool {
    let shape = (1..=MAX_BYTES).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-');
    shape && !reserved(id)
}

/// A valid id that is not a route of the plugin manager.
pub fn is_plugin(id: &str) -> bool {
    is_valid(id) && !ROUTES.contains(&id)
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
    use std::path::Path;

    use super::{is_plugin, is_valid, ROUTES};

    #[test]
    fn an_id_is_safe_as_a_directory_on_every_platform() {
        for id in ["tidy", "world-edit", "a1", "updates"] {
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
            &"a".repeat(65),
        ] {
            assert!(!is_valid(id), "{id}");
        }
    }

    #[test]
    fn a_plugin_id_is_not_a_plugin_manager_route() {
        assert!(is_plugin("tidy"));
        for route in ROUTES {
            assert!(!is_plugin(route), "{route}");
        }
    }

    fn static_segments(dir: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            let segment = name.split('.').next().unwrap();
            let pathless = segment.starts_with('_') || segment.starts_with('(');
            if pathless && entry.file_type().unwrap().is_dir() {
                static_segments(&entry.path(), found);
            } else if !pathless
                && !segment.is_empty()
                && !segment.starts_with(['$', '-'])
                && !["index", "route"].contains(&segment)
                && !found.iter().any(|seen| seen == segment)
            {
                found.push(segment.to_owned());
            }
        }
    }

    #[test]
    fn no_plugin_manager_route_is_a_plugin_id() {
        let routes =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontend/src/routes/_app/plugins");
        let mut segments = Vec::new();
        static_segments(&routes, &mut segments);
        assert!(!segments.is_empty(), "no routes under {}", routes.display());
        for segment in segments {
            assert!(
                !is_plugin(&segment),
                "'{segment}' is a plugin manager route, so it must be in ROUTES"
            );
        }
    }
}
