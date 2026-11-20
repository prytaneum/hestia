//! The launcher's types and the WIT records, both ways. Only what crosses a
//! boundary is converted: what a plugin reads goes out, what a provider answers
//! comes in.

use proto::content::ContentKind;
use proto::download::{Checksum, HashAlgorithm};
use proto::error::EntryKind;
use proto::java::{JavaRelease, JavaRuntime};
use proto::minecraft::{Artifact, Edition, Flavor, GameVersion, VersionKind};
use proto::process::{ProcessInfo, ProcessState};
use proto::profile::{
    ArgsFile, AssetIndex, InstanceProfile, Library, Native, OsArgsFile, ServerJar, ServerLaunch,
    ServerProfile, ServerRuntime,
};

use super::bindings::exports::hestia::game::{flavor_provider as fp, java_provider as jp};
use super::bindings::hestia::game::types as wit;
use super::records::{Arch, FlavorDecl, JavaPackage, PlannedFile, Prerequisite, Side};
use crate::manifest::Os;

impl From<wit::Edition> for Edition {
    fn from(edition: wit::Edition) -> Self {
        match edition {
            wit::Edition::Java => Edition::Java,
            wit::Edition::Bedrock => Edition::Bedrock,
        }
    }
}

impl From<wit::Side> for EntryKind {
    fn from(side: wit::Side) -> Self {
        match side {
            wit::Side::Server => EntryKind::Server,
            wit::Side::Client => EntryKind::Instance,
        }
    }
}

impl From<wit::Side> for Side {
    fn from(side: wit::Side) -> Self {
        match side {
            wit::Side::Server => Side::Server,
            wit::Side::Client => Side::Client,
        }
    }
}

impl From<Side> for wit::Side {
    fn from(side: Side) -> Self {
        match side {
            Side::Server => wit::Side::Server,
            Side::Client => wit::Side::Client,
        }
    }
}

impl From<wit::Os> for Os {
    fn from(os: wit::Os) -> Self {
        match os {
            wit::Os::Linux => Os::Linux,
            wit::Os::Windows => Os::Windows,
            wit::Os::Macos => Os::Macos,
        }
    }
}

impl From<Os> for wit::Os {
    fn from(os: Os) -> Self {
        match os {
            Os::Linux => wit::Os::Linux,
            Os::Windows => wit::Os::Windows,
            Os::Macos => wit::Os::Macos,
        }
    }
}

impl From<Arch> for wit::Arch {
    fn from(arch: Arch) -> Self {
        match arch {
            Arch::X64 => wit::Arch::X64,
            Arch::Aarch64 => wit::Arch::Aarch64,
        }
    }
}

impl From<ContentKind> for wit::ContentKind {
    fn from(kind: ContentKind) -> Self {
        match kind {
            ContentKind::Mod => wit::ContentKind::Mod,
            ContentKind::Modpack => wit::ContentKind::Modpack,
            ContentKind::ResourcePack => wit::ContentKind::ResourcePack,
            ContentKind::Shader => wit::ContentKind::Shader,
            ContentKind::DataPack => wit::ContentKind::DataPack,
            ContentKind::Plugin => wit::ContentKind::Plugin,
            ContentKind::BehaviorPack => wit::ContentKind::BehaviorPack,
        }
    }
}

impl From<wit::ContentKind> for ContentKind {
    fn from(kind: wit::ContentKind) -> Self {
        match kind {
            wit::ContentKind::Mod => ContentKind::Mod,
            wit::ContentKind::Modpack => ContentKind::Modpack,
            wit::ContentKind::ResourcePack => ContentKind::ResourcePack,
            wit::ContentKind::Shader => ContentKind::Shader,
            wit::ContentKind::DataPack => ContentKind::DataPack,
            wit::ContentKind::Plugin => ContentKind::Plugin,
            wit::ContentKind::BehaviorPack => ContentKind::BehaviorPack,
        }
    }
}

impl From<Edition> for wit::Edition {
    fn from(edition: Edition) -> Self {
        match edition {
            Edition::Java => wit::Edition::Java,
            Edition::Bedrock => wit::Edition::Bedrock,
        }
    }
}

impl From<VersionKind> for wit::VersionKind {
    fn from(kind: VersionKind) -> Self {
        match kind {
            VersionKind::Release => wit::VersionKind::Release,
            VersionKind::Snapshot => wit::VersionKind::Snapshot,
            VersionKind::OldBeta => wit::VersionKind::OldBeta,
            VersionKind::OldAlpha => wit::VersionKind::OldAlpha,
        }
    }
}

impl From<wit::VersionKind> for VersionKind {
    fn from(kind: wit::VersionKind) -> Self {
        match kind {
            wit::VersionKind::Release => VersionKind::Release,
            wit::VersionKind::Snapshot => VersionKind::Snapshot,
            wit::VersionKind::OldBeta => VersionKind::OldBeta,
            wit::VersionKind::OldAlpha => VersionKind::OldAlpha,
        }
    }
}

impl From<GameVersion> for wit::GameVersion {
    fn from(version: GameVersion) -> Self {
        wit::GameVersion {
            id: version.id,
            kind: version.kind.into(),
            stable: version.stable,
        }
    }
}

impl From<wit::GameVersion> for GameVersion {
    fn from(version: wit::GameVersion) -> Self {
        GameVersion {
            id: version.id,
            kind: version.kind.into(),
            stable: version.stable,
        }
    }
}

impl From<Flavor> for wit::Flavor {
    fn from(flavor: Flavor) -> Self {
        wit::Flavor {
            id: flavor.id,
            name: flavor.name,
            summary: flavor.summary,
            accepts: flavor.accepts.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<JavaRelease> for wit::JavaRelease {
    fn from(release: JavaRelease) -> Self {
        wit::JavaRelease {
            major: release.major,
            lts: release.lts,
        }
    }
}

impl From<wit::JavaRelease> for JavaRelease {
    fn from(release: wit::JavaRelease) -> Self {
        JavaRelease {
            major: release.major,
            lts: release.lts,
        }
    }
}

impl From<JavaRuntime> for wit::JavaRuntime {
    fn from(runtime: JavaRuntime) -> Self {
        wit::JavaRuntime {
            vendor: runtime.vendor,
            major: runtime.major,
            release_name: runtime.release_name,
            in_use: runtime.in_use,
        }
    }
}

impl From<proto::accounts::Account> for wit::Account {
    fn from(account: proto::accounts::Account) -> Self {
        wit::Account {
            uuid: account.uuid,
            name: account.name,
            needs_reauth: account.needs_reauth,
        }
    }
}

/// An entry's process, or `None` for one that belongs to no entry.
pub(super) fn process(info: ProcessInfo) -> Option<wit::Process> {
    let entry = proto::naming::entry_of_process(&info.id)?.to_owned();
    Some(wit::Process {
        id: info.id,
        entry,
        running: info.state == ProcessState::Running,
    })
}

impl From<wit::HashAlgorithm> for HashAlgorithm {
    fn from(algorithm: wit::HashAlgorithm) -> Self {
        match algorithm {
            wit::HashAlgorithm::Sha1 => HashAlgorithm::Sha1,
            wit::HashAlgorithm::Sha256 => HashAlgorithm::Sha256,
            wit::HashAlgorithm::Sha512 => HashAlgorithm::Sha512,
        }
    }
}

impl From<wit::Checksum> for Checksum {
    fn from(checksum: wit::Checksum) -> Self {
        Checksum {
            algorithm: checksum.algorithm.into(),
            hex: checksum.hex,
        }
    }
}

impl From<wit::Artifact> for Artifact {
    fn from(artifact: wit::Artifact) -> Self {
        Artifact {
            url: artifact.url,
            filename: artifact.filename,
            size: artifact.size,
            checksum: artifact.checksum.map(Into::into),
            unhashed: artifact.unhashed,
        }
    }
}

impl From<wit::Library> for Library {
    fn from(library: wit::Library) -> Self {
        Library {
            name: library.name,
            path: library.path,
            artifact: library.artifact.into(),
            built: library.built,
            classpath: library.classpath,
        }
    }
}

impl From<wit::Native> for Native {
    fn from(native: wit::Native) -> Self {
        Native {
            library: native.library.into(),
            exclude: native.exclude,
        }
    }
}

impl From<wit::ServerRuntime> for ServerRuntime {
    fn from(runtime: wit::ServerRuntime) -> Self {
        match runtime {
            wit::ServerRuntime::Java(java) => ServerRuntime::Java {
                jar: match java.jar {
                    wit::ServerJar::Download(artifact) => ServerJar::Download(artifact.into()),
                    wit::ServerJar::Built(filename) => ServerJar::Built { filename },
                },
                launch: match java.launch {
                    wit::ServerLaunch::Jar => ServerLaunch::Jar,
                    wit::ServerLaunch::ArgsFile(file) => ServerLaunch::ArgsFile(ArgsFile {
                        path: file.path,
                        alternatives: file
                            .alternatives
                            .into_iter()
                            .map(|alternative| OsArgsFile {
                                os: alternative.os,
                                path: alternative.path,
                            })
                            .collect(),
                    }),
                },
                java_major: java.java_major,
                jvm_args: java.jvm_args,
            },
            wit::ServerRuntime::Native(native) => ServerRuntime::Native {
                archive: native.archive.into(),
                executable: native.executable,
                env: native.env,
            },
        }
    }
}

impl From<wit::ServerProfile> for ServerProfile {
    fn from(profile: wit::ServerProfile) -> Self {
        ServerProfile {
            flavor: profile.flavor,
            game_version: profile.game_version,
            loader_version: profile.loader_version,
            runtime: profile.runtime.into(),
        }
    }
}

impl From<wit::InstanceProfile> for InstanceProfile {
    fn from(profile: wit::InstanceProfile) -> Self {
        InstanceProfile {
            flavor: profile.flavor,
            game_version: profile.game_version,
            loader_version: profile.loader_version,
            client: profile.client.into(),
            libraries: profile.libraries.into_iter().map(Into::into).collect(),
            natives: profile.natives.into_iter().map(Into::into).collect(),
            asset_index: AssetIndex {
                id: profile.asset_index.id,
                artifact: profile.asset_index.artifact.into(),
                total_size: profile.asset_index.total_size,
            },
            java_major: profile.java_major,
            main_class: profile.main_class,
            jvm_args: profile.jvm_args,
            game_args: profile.game_args,
        }
    }
}

impl From<fp::FlavorDecl> for FlavorDecl {
    fn from(decl: fp::FlavorDecl) -> Self {
        FlavorDecl {
            id: decl.id,
            name: decl.name,
            summary: decl.summary,
            edition: decl.edition.into(),
            sides: decl.sides.into_iter().map(Into::into).collect(),
            platforms: decl.platforms.into_iter().map(Into::into).collect(),
            loads: decl.loads.map(Into::into),
            requires: decl
                .requires
                .into_iter()
                .map(|required| Prerequisite {
                    command: required.command,
                    name: required.name,
                    url: required.url,
                })
                .collect(),
            loader: decl.loader,
            compatible: decl.compatible,
            interchange: decl.interchange,
        }
    }
}

impl From<fp::PlannedFile> for PlannedFile {
    fn from(file: fp::PlannedFile) -> Self {
        PlannedFile {
            artifact: file.artifact.into(),
            path: file.path,
        }
    }
}

impl From<jp::JavaPackage> for JavaPackage {
    fn from(package: jp::JavaPackage) -> Self {
        JavaPackage {
            vendor: package.vendor,
            major: package.major,
            release_name: package.release_name,
            url: package.url,
            archive_name: package.archive_name,
            checksum: package.checksum.into(),
            size: package.size,
        }
    }
}
