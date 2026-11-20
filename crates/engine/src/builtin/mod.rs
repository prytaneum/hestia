mod content;
mod instances;
mod servers;

use std::sync::Arc;

use kernel::Builtin;

pub fn builtins() -> Vec<Arc<dyn Builtin>> {
    vec![
        Arc::new(servers::Servers),
        Arc::new(instances::Instances),
        Arc::new(content::Content),
    ]
}
