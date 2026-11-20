//! Eclipse Temurin through the core Java roster: a runtime resolves and installs from a
//! recorded Adoptium index, with no network.

use std::io::Write;
use std::sync::Arc;

use crate::fixture;
use async_trait::async_trait;
use engine::{Adoptium, Cancel, Java, JavaPackage, JavaProvider, JavaTarget};
use proto::download::{Checksum, HashAlgorithm};
use proto::java::JavaRelease;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn archive() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("jdk-21/bin/java", zip::write::SimpleFileOptions::default())
        .expect("entry");
    zip.write_all(b"#!/bin/sh\n").expect("body");
    zip.finish().expect("zip").into_inner()
}

async fn serve(archive: Vec<u8>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let base = format!(
        "http://127.0.0.1:{}",
        listener.local_addr().expect("addr").port()
    );
    let sha = hex::encode(Sha256::digest(&archive));
    let assets = format!(
        r#"[{{"release_name":"jdk-21.0.1+12","binary":{{"os":"linux","architecture":"x64","image_type":"jdk","package":{{"link":"{base}/jdk.zip","name":"jdk.zip","checksum":"{sha}","size":{}}}}}}}]"#,
        archive.len()
    );
    let index = r#"{"available_releases":[17,21],"available_lts_releases":[17,21]}"#;
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let (assets, archive) = (assets.clone(), archive.clone());
            tokio::spawn(async move {
                let mut scratch = [0u8; 2048];
                let read = socket.read(&mut scratch).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&scratch[..read]).to_string();
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let body: Vec<u8> = if path.starts_with("/v3/info/available_releases") {
                    index.as_bytes().to_vec()
                } else if path.starts_with("/v3/assets/latest/21/hotspot") {
                    assets.into_bytes()
                } else {
                    archive
                };
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(&body).await;
                let _ = socket.flush().await;
            });
        }
    });
    base
}

#[tokio::test]
async fn adoptium_installs_a_runtime_through_the_core_roster() {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return;
    }
    let home = tempfile::tempdir().expect("temp home");
    let base = serve(archive()).await;
    let java = Java::with_default(
        home.path().join("java"),
        Arc::new(Adoptium::at(base, fixture::loopback())),
    );

    let releases = java.releases("adoptium").await.expect("releases");
    assert_eq!(
        releases
            .iter()
            .map(|r| (r.major, r.lts))
            .collect::<Vec<_>>(),
        [(17, true), (21, true)]
    );
    assert!(java.download_size("adoptium", 21).await.expect("size") > 0);

    let outcome = java
        .install("adoptium", 21, false, &Cancel::new(), |_| {})
        .await
        .expect("install");
    assert_eq!(outcome.runtime.release_name, "jdk-21.0.1+12");
    assert!(outcome.runtime.executable.is_file());
    assert_eq!(java.download_size("adoptium", 21).await.expect("size"), 0);

    java.download_size("adoptium", 17)
        .await
        .expect_err("no build of 17 is published");
}

struct Plugged {
    base: String,
    checksum: String,
}

#[async_trait]
impl JavaProvider for Plugged {
    fn id(&self) -> &str {
        "acme.jdk"
    }

    async fn releases(&self) -> anyhow::Result<Vec<JavaRelease>> {
        Ok(vec![JavaRelease {
            major: 21,
            lts: true,
        }])
    }

    async fn resolve(&self, major: i32, _: &JavaTarget) -> anyhow::Result<JavaPackage> {
        anyhow::ensure!(major == 21, "no build of {major}");
        Ok(JavaPackage {
            vendor: "acme".into(),
            major,
            release_name: "acme-21".into(),
            url: format!("{}/jdk.zip", self.base),
            archive_name: "jdk.zip".into(),
            checksum: Checksum {
                algorithm: HashAlgorithm::Sha256,
                hex: self.checksum.clone(),
            },
            size: 0,
            policy: fixture::loopback(),
        })
    }
}

#[tokio::test]
async fn a_distribution_a_plugin_registers_installs_by_its_namespaced_id_until_it_leaves() {
    if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return;
    }
    let home = tempfile::tempdir().expect("temp home");
    let bytes = archive();
    let base = serve(bytes.clone()).await;
    let java = Java::with_default(
        home.path().join("java"),
        Arc::new(Adoptium::at(base.clone(), fixture::loopback())),
    );
    java.register(
        "acme",
        Arc::new(Plugged {
            base,
            checksum: hex::encode(Sha256::digest(&bytes)),
        }),
    )
    .expect("namespaced");

    assert_eq!(java.releases("jdk").await.expect("bare name")[0].major, 21);
    java.install("acme.jdk", 17, false, &Cancel::new(), |_| {})
        .await
        .err()
        .expect("the provider has no build of 17");
    assert!(
        java.installed().is_empty(),
        "a failed resolve installs nothing"
    );
    let outcome = java
        .install("acme.jdk", 21, false, &Cancel::new(), |_| {})
        .await
        .expect("install");
    assert_eq!(outcome.runtime.vendor, "acme");

    assert_eq!(java.unregister("acme"), 1);
    java.provider("acme.jdk")
        .err()
        .expect("gone with its owner");
    assert_eq!(java.installed().len(), 1, "what it installed stays");
}
