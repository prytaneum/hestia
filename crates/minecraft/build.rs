use std::env;
use std::path::PathBuf;
use std::process::Command;

const WATCHED: &[&str] = &[
    "java/src",
    "java/build.gradle.kts",
    "java/settings.gradle.kts",
    "java/gradle.properties",
    "java/gradle/wrapper",
];

fn main() {
    for path in WATCHED {
        println!("cargo:rerun-if-changed={path}");
    }
    println!("cargo:rerun-if-env-changed=JAVA_HOME");

    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let project = manifest_dir.join("java");
    let wrapper = project.join(if cfg!(windows) {
        "gradlew.bat"
    } else {
        "gradlew"
    });

    let mut build_dir = std::ffi::OsString::from("-Phestia.buildDir=");
    build_dir.push(out_dir.join("java"));

    let status = Command::new(&wrapper)
        .current_dir(&project)
        .arg("shadowJar")
        .arg(build_dir)
        .arg("--project-cache-dir")
        .arg(out_dir.join("gradle"))
        .args(["--no-daemon", "--quiet"])
        .status()
        .unwrap_or_else(|error| {
            panic!(
                "failed to run {}: {error}; a JDK is required to build the minecraft crate",
                wrapper.display()
            )
        });
    assert!(status.success(), "gradle build failed with {status}");
}
