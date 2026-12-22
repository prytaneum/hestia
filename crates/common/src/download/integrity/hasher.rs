use std::fmt::Write;

use sha1::Digest;

use crate::download::Checksum;

pub(in crate::download) enum Hasher {
    Md5(md5::Md5),
    Sha1(sha1::Sha1),
    Sha256(sha2::Sha256),
}

impl Hasher {
    pub(in crate::download) fn new(checksum: &Checksum) -> Self {
        match checksum {
            Checksum::Md5(_) => Self::Md5(md5::Md5::new()),
            Checksum::Sha1(_) => Self::Sha1(sha1::Sha1::new()),
            Checksum::Sha256(_) => Self::Sha256(sha2::Sha256::new()),
        }
    }

    pub(in crate::download) fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Md5(hasher) => hasher.update(bytes),
            Self::Sha1(hasher) => hasher.update(bytes),
            Self::Sha256(hasher) => hasher.update(bytes),
        }
    }

    pub(in crate::download) fn finish(self) -> String {
        match self {
            Self::Md5(hasher) => Self::hex(&hasher.finalize()),
            Self::Sha1(hasher) => Self::hex(&hasher.finalize()),
            Self::Sha256(hasher) => Self::hex(&hasher.finalize()),
        }
    }

    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
                let _ = write!(out, "{byte:02x}");
                out
            })
    }
}
