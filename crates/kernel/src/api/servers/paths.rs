//! The check is lexical: `server.properties` holds the RCON password and is refused wherever it
//! appears. A link inside the tree that points out of it is the files layer's to refuse.

const SECRET: &str = "server.properties";

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refused {
    Malformed,
    Secret,
    Outside,
}

fn segments(path: &str) -> Result<Vec<&str>, Refused> {
    if path.contains(['\\', ':', '\0']) {
        return Err(Refused::Malformed);
    }
    let mut kept = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => return Err(Refused::Malformed),
            _ if short_name(segment) => return Err(Refused::Malformed),
            _ => kept.push(segment),
        }
    }
    Ok(kept)
}

/// A Windows 8.3 alias (`SERVER~1.PRO`) names a file under another spelling.
fn short_name(segment: &str) -> bool {
    segment
        .split_once('~')
        .is_some_and(|(_, after)| after.starts_with(|c: char| c.is_ascii_digit()))
}

/// NTFS ignores case and trailing dots and spaces in a name.
fn is_secret(segment: &str) -> bool {
    segment
        .trim_end_matches(['.', ' '])
        .eq_ignore_ascii_case(SECRET)
}

pub(super) fn confine(scope: &[String], path: &str) -> Result<String, Refused> {
    let wanted = segments(path)?;
    if wanted.iter().any(|segment| is_secret(segment)) {
        return Err(Refused::Secret);
    }
    let under = scope
        .iter()
        .filter_map(|listed| segments(listed).ok())
        .any(|listed| !listed.is_empty() && wanted.starts_with(&listed));
    match under {
        true => Ok(wanted.join("/")),
        false => Err(Refused::Outside),
    }
}

#[cfg(test)]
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
        ];
        for asked in malformed {
            assert_eq!(confine(&scope, asked), Err(Refused::Malformed), "{asked:?}");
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
