use crate::host::{Arch, Host, Os};

pub(super) fn os(host: Host) -> &'static str {
    match host.os {
        Os::Linux => "linux",
        Os::MacOs => "mac",
        Os::Windows => "windows",
    }
}

pub(super) fn arch(host: Host) -> &'static str {
    match host.arch {
        Arch::X64 => "x64",
        Arch::X86 => "x86",
        Arch::Arm64 => "aarch64",
    }
}
