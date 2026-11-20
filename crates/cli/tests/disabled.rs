//! The real `hestia` binary against a daemon that answers every call as a
//! disabled plugin would.

use std::path::{Path, PathBuf};

use ipc::protocol::{decode_request, encode_response, Response};

#[cfg(unix)]
fn endpoint(home: &Path) -> PathBuf {
    home.join("hestiad.sock")
}

#[cfg(windows)]
fn endpoint(home: &Path) -> PathBuf {
    let name = home.file_name().expect("a temp dir name").to_string_lossy();
    PathBuf::from(format!(r"\\.\pipe\{name}"))
}

#[tokio::test]
async fn a_command_of_a_disabled_plugin_prints_the_enable_hint_and_fails() {
    let home = tempfile::tempdir().expect("temp home");
    let socket = endpoint(home.path());
    let listener = ipc::bind(&socket).await.expect("bind the fake daemon");
    tokio::spawn(async move {
        while let Ok((conn, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (mut reader, mut writer) = conn.into_split();
                while let Ok(Some(frame)) = reader.recv().await {
                    let Ok(request) = decode_request(&frame) else {
                        continue;
                    };
                    let mut response = Response::failure(
                        serde_json::json!({ "kind": "plugin_disabled", "plugin": "servers" }),
                    );
                    response.id = request.id;
                    if writer.send(&encode_response(&response)).await.is_err() {
                        return;
                    }
                }
            });
        }
    });

    let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_hestia"))
        .args(["server", "list"])
        .env("HESTIA_SOCK", &socket)
        .env("HESTIA_HOME", home.path())
        .output()
        .await
        .expect("run hestia");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("plugin 'servers' is disabled"), "{stderr}");
    assert!(stderr.contains("hestia plugin enable servers"), "{stderr}");
}
