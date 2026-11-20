#[derive(Debug, Clone, Copy)]
pub struct Descriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub provides: Option<&'static str>,
    pub requires: &'static [&'static str],
}

/// The registry holds its lock while it calls `enable` and `disable`, and the router reads
/// that lock on every call to a plugin-owned channel. Both must return promptly (register or
/// unregister, never wait on work) and must not reach the registry.
pub trait Builtin: Send + Sync {
    fn descriptor(&self) -> Descriptor;

    fn table(&self) -> Option<crate::grant::Table> {
        None
    }
    fn enable(&self) -> anyhow::Result<()>;
    fn disable(&self);
}
