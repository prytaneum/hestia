use indicatif::HumanBytes;

pub fn bytes(amount: u64) -> String {
    HumanBytes(amount).to_string()
}

pub fn share(used: u64, total: u64) -> String {
    let permille = used.saturating_mul(1000) / total.max(1);
    format!("{}.{}%", permille / 10, permille % 10)
}
