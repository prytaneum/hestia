use super::Features;
use crate::host::{Arch, Os};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Environment {
    pub os: Os,
    pub arch: Arch,
    pub features: Features,
}
