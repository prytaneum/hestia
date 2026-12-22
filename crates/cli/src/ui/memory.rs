use std::num::NonZeroU32;

const MIB_PER_GIB: u32 = 1024;

pub fn parse_memory(raw: &str) -> Result<NonZeroU32, String> {
    let unit = raw.chars().last().map(|unit| unit.to_ascii_uppercase());
    let scale = match unit {
        Some('G') => MIB_PER_GIB,
        Some('M') => 1,
        _ => return Err("expected a size such as 4G or 512M".to_owned()),
    };
    raw[..raw.len() - 1]
        .parse::<u32>()
        .ok()
        .and_then(|amount| amount.checked_mul(scale))
        .and_then(NonZeroU32::new)
        .ok_or_else(|| "expected a size such as 4G or 512M".to_owned())
}

pub fn memory(mib: u32) -> String {
    if mib.is_multiple_of(MIB_PER_GIB) {
        format!("{}G", mib / MIB_PER_GIB)
    } else {
        format!("{mib}M")
    }
}
