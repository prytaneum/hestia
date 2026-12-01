//! The check is lexical: `server.properties` holds the RCON password and is refused wherever it
//! appears, and the rules are the same on every OS. A path that resolves to it through a link is
//! the file tree's to refuse.

const SECRET: &str = "server.properties";
const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

#[cfg(feature = "sandbox")]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    Malformed,
    Secret,
    Outside,
}

fn segments(path: &str) -> Option<Vec<&str>> {
    if path.contains(['\\', ':', '\0']) {
        return None;
    }
    let mut kept = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => return None,
            _ if short_name(segment) || device(segment) => return None,
            _ => kept.push(segment),
        }
    }
    Some(kept)
}

/// A Windows 8.3 alias (`SERVER~1.PRO`) names a file under another spelling.
fn short_name(segment: &str) -> bool {
    segment
        .split_once('~')
        .is_some_and(|(_, after)| after.starts_with(|c: char| c.is_ascii_digit()))
}

/// Windows opens `CON`, `COM1` and the like for any extension, in any case.
fn device(segment: &str) -> bool {
    let stem = segment
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    if DEVICES
        .iter()
        .any(|device| stem.eq_ignore_ascii_case(device))
    {
        return true;
    }
    let mut chars = stem.chars();
    let prefix: String = chars.by_ref().take(3).collect();
    let numbered = prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT");
    numbered && matches!(chars.next(), Some('1'..='9' | '¹' | '²' | '³')) && chars.next().is_none()
}

/// One file name that is safe to create on every OS: no separator, colon, quote or NUL, no
/// leading dot, no trailing dot or space (NTFS drops them), and not a name Windows reserves or
/// aliases (8.3).
pub fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !short_name(name)
        && !name.starts_with('.')
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':', '"', '\0'])
        && !device(name)
}

/// NTFS ignores case and trailing dots and spaces in a name.
fn is_secret(segment: &str) -> bool {
    segment
        .trim_end_matches(['.', ' '])
        .eq_ignore_ascii_case(SECRET)
}

pub(crate) fn listed(path: &str) -> Result<(), &'static str> {
    match segments(path) {
        None => {
            Err("is not a plain relative path: no `..`, backslash, colon, device name or 8.3 alias")
        }
        Some(kept) if kept.is_empty() => Err("names the server's whole directory"),
        Some(kept) if kept.iter().any(|segment| is_secret(segment)) => {
            Err("names server.properties, which no plugin may reach")
        }
        Some(_) => Ok(()),
    }
}

#[cfg(feature = "sandbox")]
pub(crate) fn confine(scope: &[String], path: &str) -> Result<String, Refused> {
    let wanted = segments(path).ok_or(Refused::Malformed)?;
    if wanted.iter().any(|segment| is_secret(segment)) {
        return Err(Refused::Secret);
    }
    let under = scope
        .iter()
        .filter_map(|listed| segments(listed))
        .any(|listed| !listed.is_empty() && wanted.starts_with(&listed));
    match under {
        true => Ok(wanted.join("/")),
        false => Err(Refused::Outside),
    }
}

#[cfg(all(test, feature = "sandbox"))]
mod tests {
    use super::*;

    #[test]
    fn only_what_lies_under_a_listed_path_passes_and_server_properties_never_does() {
        let scope = vec![
            "mods".to_owned(),
            "config/app.toml".to_owned(),
            "../escape".to_owned(),
            ".".to_owned(),
        ];
        let allowed = [
            ("mods", "mods"),
            ("mods/a.jar", "mods/a.jar"),
            ("/mods//./sub/b.jar", "mods/sub/b.jar"),
            ("config/app.toml", "config/app.toml"),
        ];
        for (asked, plain) in allowed {
            assert_eq!(confine(&scope, asked).as_deref(), Ok(plain), "{asked}");
        }
        let outside = [
            "",
            ".",
            "config",
            "config/other.toml",
            "modsx",
            "world",
            "escape",
        ];
        for asked in outside {
            assert_eq!(confine(&scope, asked), Err(Refused::Outside), "{asked}");
        }
        let malformed = [
            "mods/../server.properties",
            "mods/..",
            "../mods",
            r"mods\a.jar",
            "mods/a:b",
            "mods/SERVER~1.PRO",
            "mods/\0",
            "mods/CON",
            "mods/nul.txt",
            "mods/Com1.tar.gz",
            "mods/LPT9. ",
            "mods/COM\u{b9}",
        ];
        for asked in malformed {
            assert_eq!(confine(&scope, asked), Err(Refused::Malformed), "{asked:?}");
        }
        let kept = [
            "mods/COM",
            "mods/COM10",
            "mods/console.jar",
            "mods/auxiliary",
        ];
        for asked in kept {
            assert!(confine(&scope, asked).is_ok(), "{asked}");
        }
        for name in [
            "sodium-1.0.jar",
            "COM10",
            "console.jar",
            "a b.zip",
            "x (1).jar",
        ] {
            assert!(is_plain_name(name), "{name}");
        }
        for name in [
            "",
            ".hidden",
            "a/b",
            r"a\b",
            "a:stream",
            "a\"b",
            "NUL.jar",
            "con",
            "Lpt1.txt",
            "mod.jar.",
            "mod.jar ",
            "HESTIA~1.JSO",
        ] {
            assert!(!is_plain_name(name), "{name:?}");
        }
        let listed = vec!["mods".to_owned(), "config".to_owned()];
        let secret = [
            "server.properties",
            "SERVER.PROPERTIES",
            "Server.Properties.",
            "server.properties ",
            "mods/server.properties",
            "config/Server.Properties",
        ];
        for asked in secret {
            assert_eq!(confine(&listed, asked), Err(Refused::Secret), "{asked}");
        }
        let everything = vec!["".to_owned()];
        assert_eq!(confine(&everything, "mods"), Err(Refused::Outside));
    }
}
