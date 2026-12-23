use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::ServerError;
use crate::core::fs::{self, Locks};
use crate::core::properties::Properties;

pub(super) const FILE: &str = "server.properties";
pub(super) const PORT_KEY: &str = "server-port";

#[derive(Default)]
pub(super) struct PropertiesFiles {
    turns: Locks<PathBuf>,
}

impl PropertiesFiles {
    pub(super) async fn read(&self, dir: &Path) -> Result<Properties, ServerError> {
        let path = dir.join(FILE);
        match tokio::fs::read(&path).await {
            Ok(bytes) => Ok(Properties::decode(&bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Properties::decode(&[])),
            Err(error) => Err(ServerError::io(&path)(error)),
        }
    }

    pub(super) async fn edit(
        &self,
        dir: &Path,
        change: impl FnOnce(&mut Properties) -> bool,
    ) -> Result<Properties, ServerError> {
        let _turn = self.turns.acquire(&dir.to_path_buf()).await;
        let mut properties = self.read(dir).await?;
        if change(&mut properties) {
            write(dir, &properties).await?;
        }
        Ok(properties)
    }

    pub(super) async fn edit_over(
        &self,
        dir: &Path,
        rewrite: impl Future<Output = Result<(), ServerError>>,
        change: impl FnOnce(&mut Properties),
    ) -> Result<(), ServerError> {
        let _turn = self.turns.acquire(&dir.to_path_buf()).await;
        let mut properties = self.read(dir).await?;
        rewrite.await?;
        change(&mut properties);
        write(dir, &properties).await
    }
}

async fn write(dir: &Path, properties: &Properties) -> Result<(), ServerError> {
    let path = dir.join(FILE);
    fs::write_atomic(&path, &properties.encode())
        .await
        .map_err(ServerError::io(&path))
}
