use std::collections::BTreeMap;

use db::settings::Setting;
use db::{Database, Repository};
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use super::SyncKind;
use super::entry::{Agreed, Entry};
use crate::instance::InstanceError;

const OPTION_CHOICES: &str = "sync.options";

pub struct Store<'a> {
    db: &'a Database,
}

pub struct Participation {
    pub excluded: bool,
    pub agreed: Option<Agreed>,
}

impl<'a> Store<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub async fn shared(&self, kind: SyncKind) -> Result<Option<Vec<Entry>>, InstanceError> {
        self.db
            .instance_sync()
            .shared(kind.into())
            .await?
            .map(|json| parse(&json))
            .transpose()
    }

    pub async fn set_shared(&self, kind: SyncKind, shared: &[Entry]) -> Result<(), InstanceError> {
        Ok(self
            .db
            .instance_sync()
            .set_shared(kind.into(), &json(&shared)?)
            .await?)
    }

    pub async fn disable(&self, kind: SyncKind) -> Result<(), InstanceError> {
        Ok(self.db.instance_sync().disable(kind.into()).await?)
    }

    pub async fn participation(
        &self,
        id: Uuid,
        kind: SyncKind,
    ) -> Result<Participation, InstanceError> {
        let row = self
            .db
            .instance_sync()
            .participation(id, kind.into())
            .await?;
        Ok(Participation {
            excluded: row.as_ref().is_some_and(|row| row.excluded),
            agreed: row
                .and_then(|row| row.agreed)
                .map(|json| parse(&json))
                .transpose()?,
        })
    }

    pub async fn settle(
        &self,
        id: Uuid,
        kind: SyncKind,
        shared: &[Entry],
        agreed: &Agreed,
    ) -> Result<(), InstanceError> {
        Ok(self
            .db
            .instance_sync()
            .settle(id, kind.into(), &json(&shared)?, &json(agreed)?)
            .await?)
    }

    pub async fn set_excluded(
        &self,
        id: Uuid,
        kind: SyncKind,
        excluded: bool,
    ) -> Result<(), InstanceError> {
        Ok(self
            .db
            .instance_sync()
            .set_excluded(id, kind.into(), excluded)
            .await?)
    }

    pub async fn option_choices(&self) -> Result<BTreeMap<String, bool>, InstanceError> {
        match self.db.settings().get(&OPTION_CHOICES.to_owned()).await? {
            Some(setting) => parse(&setting.value),
            None => Ok(BTreeMap::new()),
        }
    }

    pub async fn set_option_choices(
        &self,
        choices: &BTreeMap<String, bool>,
    ) -> Result<(), InstanceError> {
        Ok(self
            .db
            .settings()
            .upsert(&Setting {
                key: OPTION_CHOICES.to_owned(),
                value: json(choices)?,
            })
            .await?)
    }
}

fn json(value: &impl Serialize) -> Result<String, InstanceError> {
    serde_json::to_string(value).map_err(|error| InstanceError::Internal(error.to_string()))
}

fn parse<T: DeserializeOwned>(json: &str) -> Result<T, InstanceError> {
    serde_json::from_str(json).map_err(|error| InstanceError::Internal(error.to_string()))
}
