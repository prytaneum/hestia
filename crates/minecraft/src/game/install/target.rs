use crate::core::host::Os;
use crate::java::Runtime;
use crate::launch::Runner;

pub(crate) struct InstallTarget<'a> {
    pub os: Os,
    pub runtime: &'a Runtime,
    pub runner: &'a dyn Runner,
}
