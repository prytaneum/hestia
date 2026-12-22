#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checksum {
    Md5(String),
    Sha1(String),
    Sha256(String),
}

impl Checksum {
    pub fn expected(&self) -> &str {
        match self {
            Self::Md5(hex) | Self::Sha1(hex) | Self::Sha256(hex) => hex,
        }
    }

    pub fn matches(&self, actual: &str) -> bool {
        self.expected().eq_ignore_ascii_case(actual)
    }
}
