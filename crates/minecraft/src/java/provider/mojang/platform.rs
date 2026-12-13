use crate::host::{Arch, Host, Os};

pub(super) fn platform(host: Host) -> Option<&'static str> {
    match (host.os, host.arch) {
        (Os::Linux, Arch::X64) => Some("linux"),
        (Os::Linux, Arch::X86) => Some("linux-i386"),
        (Os::MacOs, Arch::X64) => Some("mac-os"),
        (Os::MacOs, Arch::Arm64) => Some("mac-os-arm64"),
        (Os::Windows, Arch::X64) => Some("windows-x64"),
        (Os::Windows, Arch::X86) => Some("windows-x86"),
        (Os::Windows, Arch::Arm64) => Some("windows-arm64"),
        (Os::Linux, Arch::Arm64) | (Os::MacOs, Arch::X86) => None,
    }
}
