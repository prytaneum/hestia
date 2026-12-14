use crate::host::{Arch, Os};

const WINDOWS_10: &str = "^10\\.";

pub(crate) fn os_name(os: Os) -> &'static str {
    match os {
        Os::Linux => "linux",
        Os::Windows => "windows",
        Os::MacOs => "osx",
    }
}

pub(crate) fn arch_bits(arch: Arch) -> &'static str {
    match arch {
        Arch::X86 => "32",
        Arch::X64 | Arch::Arm64 => "64",
    }
}

pub(super) fn arch_matches(name: &str, arch: Arch) -> bool {
    match name {
        "x86" | "i386" | "i686" => arch == Arch::X86,
        "x64" | "x86_64" | "amd64" => arch == Arch::X64,
        "arm64" | "aarch64" => arch == Arch::Arm64,
        _ => false,
    }
}

pub(super) fn version_matches(pattern: &str, os: Os) -> bool {
    os == Os::Windows && pattern == WINDOWS_10
}
