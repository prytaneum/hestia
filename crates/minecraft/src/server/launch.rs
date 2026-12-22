use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use common::download::{Checksum, Job};
use db::Repository;
use uuid::Uuid;

use super::session::Session;
use super::{ServerError, ServerManager, dialect};
use crate::core::host::Host;
use crate::core::properties::Properties;
use crate::game::{Download, ResolvedVersion, Side, VersionInfo};
use crate::java::{JavaError, Vendor, bundle};
use crate::loader::LoaderKind;
use crate::process::{Entry, LaunchSpec};

const LOG4J_GROUP: &str = "org.apache.logging.log4j";
const LOG4J_CORE: &str = "log4j-core";
const LOG4J_NO_LOOKUPS: &str = "-Dlog4j2.formatMsgNoLookups=true";
const LOG4J_CONFIG: &str = "-Dlog4j.configurationFile=";
const LOG4J_BETA9: (&str, &str) = (
    "log4j2_17-111.xml",
    "4bb89a97a66f350bc9f73b3ca8509632682aea2e",
);
const LOG4J_2_8: (&str, &str) = (
    "log4j2_112-116.xml",
    "02937d122c86ce73319ef9975b58896fc1b491d1",
);
const OBJECTS_URL: &str = "https://piston-data.mojang.com/v1/objects";

const ENCODING: [&str; 3] = [
    "-Dfile.encoding=UTF-8",
    "-Dstdout.encoding=UTF-8",
    "-Dstderr.encoding=UTF-8",
];
const AGENT_MODE: &str = "server";
pub(super) const READY: [&str; 2] = ["Done (", "! For help, type "];
const NO_GUI: &str = "nogui";
const PORT_KEY: &str = "server-port";
const ADDRESS_KEY: &str = "server-ip";
const DEFAULT_PORT: u16 = 25565;

impl ServerManager {
    pub(super) async fn release(
        &self,
        game: &str,
    ) -> Result<(ResolvedVersion, Download), ServerError> {
        let resolved = self
            .toolkit
            .loaders
            .resolve(game, LoaderKind::Vanilla, None)
            .await?;
        let download = resolved
            .info
            .download(Side::Server)
            .cloned()
            .ok_or_else(|| ServerError::NoServer(game.to_owned()))?;
        Ok((resolved, download))
    }

    pub(super) async fn prepare(
        &self,
        id: Uuid,
        session: &Session,
    ) -> Result<LaunchSpec, ServerError> {
        let record = self
            .db
            .servers()
            .get(&id)
            .await?
            .ok_or_else(|| ServerError::UnknownServer(id.to_string()))?;
        let paths = &self.toolkit.paths;
        session.note(format!("Preparing Minecraft {}", record.game_version));
        let (resolved, download) = self.release(&record.game_version).await?;
        let jar = paths.game_jar(&resolved.game, Side::Server);
        self.toolkit
            .downloader
            .fetch(
                Job::new(download.url, &jar)
                    .size(download.size)
                    .checksum(Checksum::Sha1(download.sha1)),
            )
            .await?;

        let requirement = resolved.info.java_requirement();
        let host = Host::current().ok_or(JavaError::UnsupportedPlatform)?;
        let mut installing = false;
        let runtime = self
            .toolkit
            .java
            .ensure(&requirement, host.arch, Vendor::default(), |_| {
                if !installing {
                    installing = true;
                    session.note(format!("Installing Java {}", requirement.major));
                }
            })
            .await?;

        let bundle_dir = paths.bundle_dir();
        let agent = bundle::install(&bundle_dir)
            .await
            .map_err(ServerError::io(&bundle_dir))?;
        let mut jvm_args = vec![
            format!("-javaagent:{}={AGENT_MODE}", agent.display()),
            format!("-Xmx{}M", record.memory_max),
        ];
        jvm_args.extend(ENCODING.map(str::to_owned));
        jvm_args.extend(self.log4j_patch(&resolved.info).await?);
        jvm_args.extend(record.jvm_args.iter().cloned());

        let properties = self
            .adapt_properties(id, resolved.info.release_time, session)
            .await?;
        check_port(&properties)?;

        let dir = self.dir(id);
        let java_home = runtime.home();
        Ok(LaunchSpec {
            java: runtime.executable,
            java_home: java_home.clone(),
            entry: Entry::Jar(jar),
            game_dir: dir.clone(),
            memory_max: record.memory_max,
            jvm_args,
            game_args: vec![NO_GUI.to_owned()],
            env: Vec::new(),
            read_only: [
                paths.version_dir(&resolved.game),
                paths.log_configs(),
                bundle_dir,
            ]
            .into_iter()
            .chain(java_home)
            .collect(),
            read_write: vec![dir],
            console: true,
        })
    }

    async fn adapt_properties(
        &self,
        id: Uuid,
        released: Option<DateTime<Utc>>,
        session: &Session,
    ) -> Result<Properties, ServerError> {
        let _guard = self.properties.lock().await;
        let mut properties = self.read_properties(id).await?;
        let Some(released) = released else {
            return Ok(properties);
        };
        if dialect::adapt(&mut properties, released) {
            self.write_properties(id, &properties).await?;
        }
        for key in dialect::ignored(&properties, released) {
            session.note(format!(
                "{key}=false has no effect on this version, set the game rule instead"
            ));
        }
        Ok(properties)
    }

    async fn log4j_patch(&self, info: &VersionInfo) -> Result<Option<String>, ServerError> {
        let (name, sha1) = match info.library_version(LOG4J_GROUP, LOG4J_CORE) {
            Some("2.0-beta9") => LOG4J_BETA9,
            Some("2.8.1") => LOG4J_2_8,
            Some("2.14.1") => return Ok(Some(LOG4J_NO_LOOKUPS.to_owned())),
            _ => return Ok(None),
        };
        let config: PathBuf = self.toolkit.paths.log_configs().join(name);
        self.toolkit
            .downloader
            .fetch(
                Job::new(format!("{OBJECTS_URL}/{sha1}/{name}"), &config)
                    .checksum(Checksum::Sha1(sha1.to_owned())),
            )
            .await?;
        Ok(Some(format!("{LOG4J_CONFIG}{}", config.display())))
    }
}

fn check_port(properties: &Properties) -> Result<(), ServerError> {
    let port = properties
        .get(PORT_KEY)
        .and_then(|port| port.trim().parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let address = properties
        .get(ADDRESS_KEY)
        .and_then(|address| address.trim().parse().ok())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    match TcpListener::bind((address, port)) {
        Err(error) if error.kind() == ErrorKind::AddrInUse => Err(ServerError::PortInUse(port)),
        _ => Ok(()),
    }
}
