//! What a launch hook may adjust: the only JVM flags and Java system properties
//! (`-D<key>`) a manifest may list under `jvm`, each with the values it may be
//! set to. Names match exactly. Anything that loads code, runs a command,
//! writes a file or widens the sandbox is absent on purpose.

const KIB: u64 = 1 << 10;
const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// What the kernel accepts for an entry's value. The kernel cannot read the
/// host's memory, so heap sizes are capped by a fixed limit instead.
#[derive(Debug, Clone, Copy)]
enum Rule {
    Flag,
    /// A size such as `512M` or `4G`, within the bounds in bytes.
    Memory(u64, u64),
    Range(u64, u64),
    OneOf(&'static [&'static str]),
}

const ALLOWED: &[(&str, Rule)] = &[
    ("-Xmx", Rule::Memory(256 * MIB, 64 * GIB)),
    ("-Xms", Rule::Memory(256 * MIB, 64 * GIB)),
    ("-Xss", Rule::Memory(256 * KIB, 16 * MIB)),
    ("-XX:+ParallelRefProcEnabled", Rule::Flag),
    ("-XX:MaxGCPauseMillis", Rule::Range(1, 10_000)),
    (
        "-XX:G1HeapRegionSize",
        Rule::OneOf(&["1M", "2M", "4M", "8M", "16M", "32M"]),
    ),
    ("-Dfile.encoding", Rule::OneOf(&["UTF-8"])),
    ("-Dsun.stdout.encoding", Rule::OneOf(&["UTF-8"])),
];

const SHOWN_MAX: usize = 48;

/// Why a JVM setting was refused. A name or value a plugin supplied is shown
/// quoted and cut short, so it cannot forge a log line.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum JvmError {
    /// The plugin's grant does not list the setting.
    #[error("{0:?} is not among the plugin's granted JVM settings")]
    NotGranted(String),
    /// The setting is not on Hestia's allowlist.
    #[error("{0:?} is not on Hestia's allowlist")]
    NotAllowed(String),
    /// The value is missing, present on a flag, or outside the setting's rule.
    #[error("{0:?} does not accept the value {1:?}")]
    Value(String, String),
}

fn shown(text: &str) -> String {
    text.chars().take(SHOWN_MAX).collect()
}

fn rule(entry: &str) -> Option<Rule> {
    ALLOWED
        .iter()
        .find(|(name, _)| *name == entry)
        .map(|(_, rule)| *rule)
}

pub(super) fn allowed(entry: &str) -> bool {
    rule(entry).is_some()
}

fn memory(value: &str) -> Option<u64> {
    let scale = match value.chars().last()?.to_ascii_lowercase() {
        'k' => KIB,
        'm' => MIB,
        'g' => GIB,
        _ => return None,
    };
    let digits = &value[..value.len() - 1];
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()?.checked_mul(scale)
}

/// Checks a setting a launch hook asks for and renders the argument to pass to
/// the JVM. `granted` is the plugin's approved `jvm` values; `name` must be in
/// it and on the allowlist, and `value` (`None` for a flag) must fit the
/// setting's rule. Renders `-Xmx4G` (glued), `-XX:Name=200`, `-Dkey=value` or a
/// bare `-XX:+Flag`.
pub fn check(granted: &[String], name: &str, value: Option<&str>) -> Result<String, JvmError> {
    if !granted.iter().any(|g| g == name) {
        return Err(JvmError::NotGranted(shown(name)));
    }
    let rule = rule(name).ok_or_else(|| JvmError::NotAllowed(shown(name)))?;
    let fits = match (rule, value) {
        (Rule::Flag, None) => true,
        (Rule::Memory(min, max), Some(v)) => {
            memory(v).is_some_and(|bytes| (min..=max).contains(&bytes))
        }
        (Rule::Range(min, max), Some(v)) => {
            !v.is_empty()
                && v.bytes().all(|b| b.is_ascii_digit())
                && v.parse::<u64>().is_ok_and(|n| (min..=max).contains(&n))
        }
        (Rule::OneOf(options), Some(v)) => options.contains(&v),
        _ => false,
    };
    if !fits {
        return Err(JvmError::Value(
            shown(name),
            shown(value.unwrap_or_default()),
        ));
    }
    Ok(match value {
        None => name.to_owned(),
        Some(v) if name.starts_with("-X") && !name.starts_with("-XX:") => format!("{name}{v}"),
        Some(v) => format!("{name}={v}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_is_checked_and_rendered_for_the_command_line() {
        let granted: Vec<String> = ALLOWED
            .iter()
            .map(|(name, _)| name.to_string())
            .chain(["-javaagent".into(), "-XX:OnError".into()])
            .collect();
        let accepted = [
            ("-Xmx", Some("4G"), "-Xmx4G"),
            ("-Xmx", Some("64G"), "-Xmx64G"),
            ("-Xms", Some("256M"), "-Xms256M"),
            ("-Xss", Some("1M"), "-Xss1M"),
            (
                "-XX:+ParallelRefProcEnabled",
                None,
                "-XX:+ParallelRefProcEnabled",
            ),
            (
                "-XX:MaxGCPauseMillis",
                Some("200"),
                "-XX:MaxGCPauseMillis=200",
            ),
            (
                "-XX:G1HeapRegionSize",
                Some("8M"),
                "-XX:G1HeapRegionSize=8M",
            ),
            ("-Dfile.encoding", Some("UTF-8"), "-Dfile.encoding=UTF-8"),
        ];
        for (name, value, token) in accepted {
            assert_eq!(check(&granted, name, value).as_deref(), Ok(token));
        }
        let refused = [
            ("-Xmx", Some("65G")),
            ("-Xmx", Some("255M")),
            ("-Xmx", Some("")),
            ("-Xmx", Some("4G ")),
            ("-Xmx", Some("1G; rm -rf")),
            ("-Xmx", Some("4")),
            ("-Xmx", Some("99999999999999999999G")),
            ("-Xmx", None),
            ("-XX:MaxGCPauseMillis", Some("0")),
            ("-XX:MaxGCPauseMillis", Some("+5")),
            ("-XX:G1HeapRegionSize", Some("3M")),
            ("-Dfile.encoding", Some("latin1")),
            ("-XX:+ParallelRefProcEnabled", Some("x")),
            ("-XX:-ParallelRefProcEnabled", None),
            ("-XX:OnError", Some("x")),
            ("-javaagent", Some("x.jar")),
            ("-Xmx4G", None),
        ];
        for (name, value) in refused {
            assert!(check(&granted, name, value).is_err(), "{name}={value:?}");
        }
        assert_eq!(
            check(&granted[1..], "-Xmx", Some("4G")),
            Err(JvmError::NotGranted("-Xmx".into()))
        );
        assert_eq!(
            check(&granted, "-javaagent", Some("x")),
            Err(JvmError::NotAllowed("-javaagent".into()))
        );
        let long = "x".repeat(500);
        let Err(JvmError::Value(_, shown)) = check(&granted, "-Xmx", Some(&long)) else {
            panic!("a long value is refused");
        };
        assert_eq!(shown.len(), SHOWN_MAX);
    }
}
