use super::GameChild;
use crate::instance::InstanceError;
use crate::instance::launch::{Credentials, LaunchSpec, Session};

pub trait Runner: Send + Sync {
    fn session(&self, credentials: Credentials) -> Session;

    fn spawn(
        &self,
        spec: LaunchSpec,
        session: Session,
    ) -> Result<Box<dyn GameChild>, InstanceError>;
}
