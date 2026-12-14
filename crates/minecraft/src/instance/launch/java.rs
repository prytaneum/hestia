use common::download::Progress;

use crate::host::{Arch, Host};
use crate::instance::meta::VersionInfo;
use crate::instance::rules::{Environment, Features, arch_bits, os_name};
use crate::instance::{Instance, InstanceError, LaunchWarning};
use crate::java::{Java, JavaError, Requirement, Runtime};

const LEGACY_COMPONENT: &str = "jre-legacy";
const LEGACY_MAJOR: u32 = 8;

pub(crate) struct SelectedJava {
    pub runtime: Runtime,
    pub warnings: Vec<LaunchWarning>,
}

pub(crate) async fn select_java(
    java: &Java,
    instance: &Instance,
    info: &VersionInfo,
    host: Host,
    on_progress: impl FnMut(Progress),
) -> Result<SelectedJava, InstanceError> {
    let requirement = info.java_version.clone().unwrap_or(Requirement {
        component: Some(LEGACY_COMPONENT.to_owned()),
        major: LEGACY_MAJOR,
    });

    if let Some(id) = &instance.java_runtime {
        let runtime = java
            .runtimes()
            .await?
            .into_iter()
            .find(|runtime| runtime.id == *id)
            .ok_or_else(|| JavaError::NotFound(id.clone()))?;
        let mut warnings = Vec::new();
        if runtime.major != requirement.major {
            tracing::warn!(
                expected = requirement.major,
                found = runtime.major,
                "java override does not match the version requirement"
            );
            warnings.push(LaunchWarning::JavaMismatch {
                expected: requirement.major,
                found: runtime.major,
            });
        }
        return Ok(SelectedJava { runtime, warnings });
    }

    let arch = preferred_arch(info, host)?;
    let runtime = java.ensure(&requirement, arch, on_progress).await?;
    Ok(SelectedJava {
        runtime,
        warnings: Vec::new(),
    })
}

fn preferred_arch(info: &VersionInfo, host: Host) -> Result<Arch, InstanceError> {
    if host.arch != Arch::Arm64 || has_arm64_natives(info, host) {
        return Ok(host.arch);
    }
    match host.emulated() {
        Some(emulated) => {
            tracing::info!(arch = %emulated.arch, "no arm64 natives, using emulated java");
            Ok(emulated.arch)
        }
        None => Err(InstanceError::UnsupportedPlatform),
    }
}

fn has_arm64_natives(info: &VersionInfo, host: Host) -> bool {
    let environment = Environment {
        os: host.os,
        arch: Arch::Arm64,
        features: Features::default(),
    };
    crate::instance::install::applicable(&info.libraries, &environment).any(|library| {
        let classifier = library.key().and_then(|(_, _, classifier)| classifier);
        let native = library.natives_classifier(os_name(host.os), arch_bits(Arch::Arm64));
        classifier
            .into_iter()
            .chain(native.as_deref())
            .any(|classifier| classifier.starts_with("natives-") && classifier.ends_with("arm64"))
    })
}
