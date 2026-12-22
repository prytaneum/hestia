use common::error::ErrorPayload;
use minecraft::instance::{LaunchWarning, Stage};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(
    tag = "state",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum InstanceStatus {
    Idle,
    Resolving,
    Java {
        done: u64,
        total: u64,
    },
    Downloading {
        done: u64,
        total: u64,
    },
    Processing {
        done: u64,
        total: u64,
    },
    Copying {
        done: u64,
        total: u64,
    },
    Exporting {
        done: u64,
        total: u64,
    },
    Starting,
    Running {
        pid: Option<u32>,
        offline: bool,
        memory_max: Option<u32>,
        warnings: Vec<LaunchWarning>,
    },
    Exited {
        code: Option<i32>,
    },
    Failed {
        error: ErrorPayload,
    },
}

impl InstanceStatus {
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            Self::Resolving
                | Self::Java { .. }
                | Self::Downloading { .. }
                | Self::Processing { .. }
                | Self::Copying { .. }
                | Self::Exporting { .. }
                | Self::Starting
                | Self::Running { .. }
        )
    }

    pub fn is_settled(&self) -> bool {
        matches!(self, Self::Exited { .. } | Self::Failed { .. })
    }
}

impl From<Stage> for InstanceStatus {
    fn from(stage: Stage) -> Self {
        match stage {
            Stage::Resolving => Self::Resolving,
            Stage::Java { done, total } => Self::Java { done, total },
            Stage::Downloading { done, total } => Self::Downloading { done, total },
            Stage::Processing { done, total } => Self::Processing { done, total },
            Stage::Copying { done, total } => Self::Copying { done, total },
            Stage::Exporting { done, total } => Self::Exporting { done, total },
            Stage::Starting => Self::Starting,
        }
    }
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct StatusEvent {
    pub id: Uuid,
    #[serde(flatten)]
    pub status: InstanceStatus,
}
