use std::path::Path;

use uuid::Uuid;

use super::{InstanceError, Instances};
use crate::content::existing_world;
use crate::game::{QuickPlayArguments, VersionInfo};
use crate::java::bundle;
use crate::launch::client::{QuickPlay, QuickPlayTarget, escape, is_safe};
use crate::multiplayer::{MultiplayerError, ServerAddress, resolve};

impl Instances {
    pub(super) async fn check_quick_play(
        &self,
        id: Uuid,
        quick_play: &QuickPlay,
    ) -> Result<(), InstanceError> {
        match quick_play {
            QuickPlay::World { name } => {
                if !is_safe(name) {
                    return Err(InstanceError::QuickPlayUnsupported);
                }
                existing_world(&self.dir(id), name).await?;
            }
            QuickPlay::Server { address } => {
                ServerAddress::parse(address)?;
                if !is_safe(address) {
                    return Err(MultiplayerError::InvalidAddress(address.clone()).into());
                }
            }
        }
        Ok(())
    }
}

pub(super) async fn target(
    info: &VersionInfo,
    quick_play: &QuickPlay,
    bundle_dir: &Path,
) -> Result<QuickPlayTarget, InstanceError> {
    match (quick_play, info.quick_play()) {
        (QuickPlay::World { name }, QuickPlayArguments::Modern { unescaped }) => {
            Ok(QuickPlayTarget::World(argument(name, unescaped)))
        }
        (QuickPlay::Server { address }, QuickPlayArguments::Modern { unescaped }) => {
            Ok(QuickPlayTarget::Server(argument(address.trim(), unescaped)))
        }
        (QuickPlay::Server { address }, QuickPlayArguments::Server) => {
            let ServerAddress { host, port } = resolve(&ServerAddress::parse(address)?).await;
            Ok(QuickPlayTarget::LegacyServer { host, port })
        }
        (QuickPlay::Server { address }, QuickPlayArguments::Injected) => {
            let ServerAddress { host, port } = resolve(&ServerAddress::parse(address)?).await;
            let agent = bundle::install(bundle_dir)
                .await
                .map_err(InstanceError::io(bundle_dir))?;
            Ok(QuickPlayTarget::InjectedServer { host, port, agent })
        }
        _ => Err(InstanceError::QuickPlayUnsupported),
    }
}

fn argument(value: &str, unescaped: bool) -> String {
    if unescaped {
        escape(value)
    } else {
        value.to_owned()
    }
}
