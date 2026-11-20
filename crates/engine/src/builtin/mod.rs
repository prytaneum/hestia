//! The built-in plugins: Hestia's own features, registered through the plugin
//! registry so each can be turned off. Each owns its contracts through
//! `Contract::OWNERS`.

mod content;
mod instances;
mod servers;

use std::sync::Arc;

use kernel::Builtin;

/// The built-ins compiled into `hestiad`. `content` requires neither entry
/// plugin: it works on the entries of whichever is enabled.
pub fn builtins() -> Vec<Arc<dyn Builtin>> {
    vec![
        Arc::new(servers::Servers),
        Arc::new(instances::Instances),
        Arc::new(content::Content),
    ]
}
