/// `summary` and `readme` are empty when there is none; the registry refuses an `icon` that is
/// not a PNG or WebP [`common::raster::icon`] accepts.
#[derive(Debug, Clone, Copy, Default)]
pub struct Descriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    /// Markdown, as a plugin's `README.md`.
    pub readme: &'static str,
    pub icon: Option<&'static [u8]>,
    pub provides: Option<&'static str>,
    pub requires: &'static [&'static str],
}

/// The registry holds its lock while it calls `enable` and `disable`, and the router reads
/// that lock on every call to a plugin-owned channel. Both must return promptly (register or
/// unregister, never wait on work) and must not reach the registry.
pub trait Builtin: Send + Sync {
    fn descriptor(&self) -> Descriptor;
    fn enable(&self) -> anyhow::Result<()>;
    fn disable(&self);
}
