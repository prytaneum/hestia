use std::sync::{Arc, OnceLock};

use host::vetting::Policy;
use kernel::vetting::Hosts;

fn granted(
    cell: &'static OnceLock<Arc<Policy>>,
    connect: &[&str],
    unhashed: &[&str],
) -> Arc<Policy> {
    cell.get_or_init(|| {
        let hosts = Hosts::new(connect, unhashed).expect("core hosts are valid");
        Arc::new(Policy::new(hosts))
    })
    .clone()
}

/// The files carry the SHA-1 their manifest gives; the manifests are fetched unhashed.
pub(crate) fn mojang() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    granted(
        &POLICY,
        &[
            "piston-meta.mojang.com",
            "piston-data.mojang.com",
            "launchermeta.mojang.com",
            "launcher.mojang.com",
            "libraries.minecraft.net",
            "resources.download.minecraft.net",
        ],
        &["piston-meta.mojang.com", "launchermeta.mojang.com"],
    )
}

pub(crate) fn bedrock_catalogue() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    let hosts = [
        "net-secondary.web.minecraft-services.net",
        "raw.githubusercontent.com",
    ];
    granted(&POLICY, &hosts, &hosts)
}

/// The archives carry no checksum.
pub(crate) fn bedrock() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    let hosts = ["www.minecraft.net"];
    granted(&POLICY, &hosts, &hosts)
}

pub(crate) fn accounts() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    let hosts = [
        "login.live.com",
        "device.auth.xboxlive.com",
        "sisu.xboxlive.com",
        "xsts.auth.xboxlive.com",
        "api.minecraftservices.com",
        "textures.minecraft.net",
    ];
    granted(&POLICY, &hosts, &hosts)
}

/// The API answers unhashed; the archives it links carry a SHA-256.
pub(crate) fn adoptium() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    granted(
        &POLICY,
        &[
            "api.adoptium.net",
            "github.com",
            "objects.githubusercontent.com",
            "release-assets.githubusercontent.com",
        ],
        &["api.adoptium.net"],
    )
}

/// Any public host, and nothing verifies the body.
pub(crate) fn typed() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    POLICY
        .get_or_init(|| Arc::new(Policy::new(Hosts::open_unhashed())))
        .clone()
}

/// Any public host, and a checksum is required.
pub(crate) fn untrusted() -> Arc<Policy> {
    static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();
    POLICY
        .get_or_init(|| Arc::new(Policy::new(Hosts::open())))
        .clone()
}
