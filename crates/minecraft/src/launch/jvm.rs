//! The grammar of the JVM options a launch carries: memory amounts and extra
//! arguments. Limits take the machine's installed memory in bytes, `None` where
//! it is unknown.

use proto::error::Reason;

/// Validate and normalise a memory value: digits followed by one unit char
/// (k/m/g, case-insensitive), the number nonzero, the unit upper-cased and
/// carried as far up the ladder as it divides exactly — an import that speaks
/// megabytes (Prism's `MaxMemAlloc=8192`) stores the `8G` the user chose. An
/// amount above `limit` is rejected.
pub fn normalize_memory(value: &str, limit: Option<u64>) -> Result<String, Reason> {
    let trimmed = value.trim();
    let unit = trimmed
        .chars()
        .last()
        .filter(|c| "kmgKMG".contains(*c))
        .ok_or(Reason::MemoryFormat)?;
    let digits = &trimmed[..trimmed.len() - unit.len_utf8()];
    let valid = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && digits.bytes().any(|b| b != b'0');
    if !valid {
        return Err(Reason::MemoryFormat);
    }
    let unit = unit.to_ascii_uppercase();
    if limit.is_some_and(|limit| bytes(digits, unit).is_none_or(|bytes| bytes > limit)) {
        return Err(Reason::MemoryExceedsHost);
    }
    Ok(promote(digits, unit))
}

const LADDER: [char; 3] = ['K', 'M', 'G'];

/// The amount in bytes, or `None` when it does not fit a `u64`.
fn bytes(digits: &str, unit: char) -> Option<u64> {
    let rung = LADDER.iter().position(|u| *u == unit)? as u32;
    digits
        .parse::<u64>()
        .ok()?
        .checked_mul(1024u64.checked_pow(rung + 1)?)
}

/// Carry an amount up the unit ladder while it divides exactly. A number too
/// large for `u64` is left as written — the JVM is the one that rejects it.
fn promote(digits: &str, unit: char) -> String {
    let Ok(mut amount) = digits.parse::<u64>() else {
        return format!("{digits}{unit}");
    };
    let mut at = LADDER
        .iter()
        .position(|u| *u == unit)
        .unwrap_or(LADDER.len());
    while at + 1 < LADDER.len() && amount % 1024 == 0 {
        amount /= 1024;
        at += 1;
    }
    format!("{amount}{}", LADDER.get(at).copied().unwrap_or(unit))
}

/// Whether the last `-Xms` and `-Xmx` of `args` leave a heap this machine can
/// give: neither above `limit`, and the minimum not above the maximum.
pub fn heap_fits(args: &[String], limit: Option<u64>) -> bool {
    let size = |flag: &str| {
        let value = args.iter().rev().find_map(|arg| arg.strip_prefix(flag))?;
        let unit = value.chars().last()?;
        let digits = &value[..value.len() - unit.len_utf8()];
        bytes(digits, unit.to_ascii_uppercase())
    };
    let (max, min) = (size("-Xmx"), size("-Xms"));
    let within = |amount: u64| limit.is_none_or(|limit| amount <= limit);
    max.is_none_or(within)
        && min.is_none_or(within)
        && max.zip(min).is_none_or(|(max, min)| min <= max)
}

/// Split JVM args on whitespace; every token must start with `-`.
pub fn parse_jvm_args(value: &str) -> Result<Vec<String>, Reason> {
    let mut args = Vec::new();
    for token in value.split_whitespace() {
        if !token.starts_with('-') {
            return Err(Reason::JvmArgsPrefix);
        }
        args.push(token.to_string());
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heap_must_fit_the_machine() {
        let args = |flags: &[&str]| flags.iter().map(|f| f.to_string()).collect::<Vec<_>>();
        let gib = 1u64 << 30;
        let fits = |flags: &[&str]| heap_fits(&args(flags), Some(8 * gib));
        assert!(fits(&["-Xms4G", "-Xmx8G"]));
        assert!(fits(&["-Xss1M", "-Dx=1"]));
        assert!(!fits(&["-Xmx9G"]));
        assert!(heap_fits(&args(&["-Xmx64G"]), None));
    }

    #[test]
    fn memory_is_held_to_the_installed_amount() {
        const GIB: u64 = 1024 * 1024 * 1024;
        let limit = Some(16 * GIB - 1);
        assert_eq!(normalize_memory("15G", limit).unwrap(), "15G");
        assert_eq!(normalize_memory("15360M", limit).unwrap(), "15G");
        for over in ["16G", "16384M", "32G", "99999999999999999999G"] {
            assert!(
                normalize_memory(over, limit).is_err(),
                "'{over}' must be rejected"
            );
        }
        assert_eq!(normalize_memory("16G", Some(16 * GIB)).unwrap(), "16G");
        assert_eq!(normalize_memory("64G", None).unwrap(), "64G");
    }
}
