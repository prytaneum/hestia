use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{InstanceError, Instances};
use crate::multiplayer::{MultiplayerError, NewServer, SavedServer, ServerAddress, ServerList};

impl Instances {
    pub async fn servers(&self, id: Uuid) -> Result<Vec<SavedServer>, InstanceError> {
        let mut servers = ServerList::read(&self.dir(id)).await?.servers();
        let joins: HashMap<ServerAddress, DateTime<Utc>> = self
            .db
            .server_joins()
            .of(id)
            .await?
            .into_iter()
            .map(|join| {
                let address = ServerAddress {
                    host: join.host,
                    port: join.port,
                };
                (address, join.joined_at)
            })
            .collect();
        for server in &mut servers {
            server.last_joined = ServerAddress::parse(&server.address)
                .ok()
                .and_then(|address| joins.get(&address).copied());
        }
        Ok(servers)
    }

    #[tracing::instrument(skip(self, server))]
    pub async fn add_server(&self, id: Uuid, server: &NewServer) -> Result<(), InstanceError> {
        self.edit_servers(id, |list| list.add(server)).await
    }

    #[tracing::instrument(skip(self, address, server))]
    pub async fn update_server(
        &self,
        id: Uuid,
        address: &str,
        server: &NewServer,
    ) -> Result<(), InstanceError> {
        self.edit_servers(id, |list| list.update(address, server))
            .await
    }

    #[tracing::instrument(skip(self, address))]
    pub async fn remove_server(&self, id: Uuid, address: &str) -> Result<(), InstanceError> {
        self.edit_servers(id, |list| list.remove(address)).await?;
        if let Ok(address) = ServerAddress::parse(address) {
            self.db
                .server_joins()
                .forget(id, &address.host, address.port)
                .await?;
        }
        Ok(())
    }

    pub async fn record_join(
        &self,
        id: Uuid,
        address: &ServerAddress,
    ) -> Result<(), InstanceError> {
        self.db
            .server_joins()
            .record(id, &address.host, address.port, Utc::now())
            .await?;
        Ok(())
    }

    async fn edit_servers(
        &self,
        id: Uuid,
        edit: impl FnOnce(&mut ServerList) -> Result<(), MultiplayerError>,
    ) -> Result<(), InstanceError> {
        self.get(id).await?;
        {
            let _guard = self.syncing.lock().await;
            if self.running(id).await.is_some() {
                return Err(InstanceError::Running(id));
            }
            let root = self.dir(id);
            let mut list = ServerList::read(&root).await?;
            edit(&mut list)?;
            list.write(&root).await?;
        }
        self.sync(id, None).await;
        Ok(())
    }
}
