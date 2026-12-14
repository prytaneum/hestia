use serde::Serialize;

use super::{Arch, Os};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Host {
    pub os: Os,
    pub arch: Arch,
}

impl Host {
    pub fn current() -> Option<Self> {
        if cfg!(target_env = "musl") {
            return None;
        }
        Some(Self {
            os: Os::current()?,
            arch: Arch::current()?,
        })
    }

    pub fn emulated(self) -> Option<Self> {
        match (self.os, self.arch) {
            (os @ (Os::Windows | Os::MacOs), Arch::Arm64) => Some(Self {
                os,
                arch: Arch::X64,
            }),
            _ => None,
        }
    }
}
