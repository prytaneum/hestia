use kernel::{Builtin, Descriptor};

pub struct Package {
    pub id: &'static str,
    pub name: &'static str,
    pub provides: &'static str,
}

impl Builtin for Package {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: self.id,
            name: self.name,
            provides: Some(self.provides),
            ..Descriptor::default()
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
