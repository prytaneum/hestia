use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub type Site = Arc<Mutex<HashMap<String, Vec<u8>>>>;

pub async fn serve() -> (String, Site) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let site = Site::default();
    let files = site.clone();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let files = files.clone();
            tokio::spawn(async move {
                let mut request = vec![0u8; 4096];
                let read = stream.read(&mut request).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]).into_owned();
                let path = request.split_whitespace().nth(1).unwrap_or("/").to_owned();
                let body = files.lock().unwrap().get(&path).cloned();
                let head = match &body {
                    Some(body) => format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    None => {
                        "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_owned()
                    }
                };
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(&body.unwrap_or_default()).await;
                let _ = stream.shutdown().await;
            });
        }
    });
    (base, site)
}

pub fn sign(keys: &minisign::KeyPair, body: &[u8], comment: &str) -> String {
    minisign::sign(
        Some(&keys.pk),
        &keys.sk,
        Cursor::new(body),
        Some(comment),
        None,
    )
    .unwrap()
    .to_string()
}

pub struct Publisher {
    pub name: String,
    pub keys: minisign::KeyPair,
    pub base: String,
    pub site: Site,
    pub plugins: Vec<Value>,
    pub revoked: Vec<Value>,
}

impl Publisher {
    pub async fn new(name: &str) -> Self {
        let (base, site) = serve().await;
        Publisher {
            name: name.to_owned(),
            keys: minisign::KeyPair::generate_unencrypted_keypair().unwrap(),
            base,
            site,
            plugins: Vec::new(),
            revoked: Vec::new(),
        }
    }

    pub fn key(&self) -> String {
        self.keys.pk.to_base64()
    }

    pub fn url(&self) -> String {
        format!("{}/index.json", self.base)
    }

    /// What its publisher shares: the index URL carrying the key.
    pub fn link(&self) -> String {
        kernel::Link::share(&self.url(), &self.signer())
    }

    pub fn signer(&self) -> kernel::Signer {
        kernel::Signer::parse(&self.key()).unwrap()
    }

    pub fn fingerprint(&self) -> String {
        self.signer().fingerprint()
    }

    pub fn put(&self, path: &str, body: Vec<u8>) {
        self.site.lock().unwrap().insert(path.to_owned(), body);
    }

    pub fn list(
        &mut self,
        id: &str,
        author_key: &str,
        version: &str,
        archive: Vec<u8>,
        claimed: Option<String>,
    ) {
        self.put(&format!("/{id}-{version}.hplugin"), archive.clone());
        let release = json!({
            "version": version,
            "url": format!("{}/{id}-{version}.hplugin", self.base),
            "sha256": claimed.unwrap_or_else(|| hex::encode(Sha256::digest(&archive))),
            "size": archive.len(),
        });
        let at = self.plugins.iter().position(|l| l["id"] == json!(id));
        let listing = match at {
            Some(at) => &mut self.plugins[at],
            None => {
                self.plugins
                    .push(json!({ "id": id, "author": author_key, "releases": [] }));
                self.plugins.last_mut().unwrap()
            }
        };
        listing["author"] = json!(author_key);
        let releases = listing["releases"].as_array_mut().unwrap();
        releases.retain(|r| r["version"] != json!(version));
        releases.push(release);
    }

    pub fn publish(&self, sequence: u64, expires: u64) {
        self.publish_as(&self.name, sequence, expires, &self.keys);
    }

    pub fn publish_as(
        &self,
        repository: &str,
        sequence: u64,
        expires: u64,
        keys: &minisign::KeyPair,
    ) {
        let comment = format!("hestia-index {repository} {sequence} {expires}");
        self.publish_with(repository, sequence, expires, keys, &comment);
    }

    pub fn publish_with(
        &self,
        repository: &str,
        sequence: u64,
        expires: u64,
        keys: &minisign::KeyPair,
        comment: &str,
    ) {
        self.publish_naming(
            repository,
            sequence,
            expires,
            keys,
            comment,
            &keys.pk.to_base64(),
        );
    }

    /// An index that names `named` as its key, whatever signs it.
    pub fn publish_naming(
        &self,
        repository: &str,
        sequence: u64,
        expires: u64,
        keys: &minisign::KeyPair,
        comment: &str,
        named: &str,
    ) {
        let body = json!({
            "repository": repository,
            "key": named,
            "sequence": sequence,
            "expires": expires,
            "plugins": self.plugins,
            "revoked": self.revoked,
        })
        .to_string()
        .into_bytes();
        self.put(
            "/index.json.minisig",
            sign(keys, &body, comment).into_bytes(),
        );
        self.put("/index.json", body);
    }
}
