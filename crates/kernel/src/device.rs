//! Windows opens a device or NTFS metadata for these names in any directory, in any case and
//! with any extension.

const NAMES: [&str; 8] = [
    "con", "prn", "aux", "nul", "conin$", "conout$", "clock$", "$mft",
];

/// Whether Windows reserves the file name `name`.
pub fn is_reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ')
        .to_lowercase();
    let numbered = stem
        .strip_prefix("com")
        .or_else(|| stem.strip_prefix("lpt"))
        .is_some_and(|rest| {
            let mut digits = rest.chars();
            matches!(
                digits.next(),
                Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}')
            ) && digits.next().is_none()
        });
    numbered || NAMES.contains(&stem.as_str())
}

#[cfg(test)]
mod tests {
    use super::{is_reserved, NAMES};

    #[test]
    fn every_reserved_name_is_refused_however_it_is_spelled() {
        let numbered = ["com", "lpt"].into_iter().flat_map(|prefix| {
            "0123456789\u{b9}\u{b2}\u{b3}"
                .chars()
                .map(move |digit| format!("{prefix}{digit}"))
        });
        for name in NAMES.map(String::from).into_iter().chain(numbered) {
            for spelled in [
                name.clone(),
                name.to_uppercase(),
                format!("{name}.txt"),
                format!("{name}.tar.gz"),
                format!("{name} "),
                format!("{name}."),
                format!("{name} .log"),
            ] {
                assert!(is_reserved(&spelled), "{spelled:?}");
            }
        }
        for name in [
            "",
            " con",
            "my.con",
            "com",
            "lpt",
            "COM10",
            "com10.d",
            "com\u{2074}",
            "console.jar",
            "auxiliary",
            "nulled",
            "con$",
            "clock",
            "mft",
        ] {
            assert!(!is_reserved(name), "{name:?}");
        }
    }
}
