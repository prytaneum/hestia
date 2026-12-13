use crate::host::{Arch, Host, Os};

pub(super) fn os(host: Host) -> &'static str {
    match host.os {
        Os::Linux => "linux-glibc",
        Os::MacOs => "macos",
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

pub(super) fn bitness(host: Host) -> u32 {
    match host.arch {
        Arch::X64 | Arch::Arm64 => 64,
        Arch::X86 => 32,
    }
}

pub(super) fn archive_type(host: Host) -> &'static str {
    match host.os {
        Os::Windows => "zip",
        Os::Linux | Os::MacOs => "tar.gz",
    }
}
