//! What a request carries into its handler.

use std::fmt;
use std::sync::Arc;

use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

use super::{Changed, Pinned};
use crate::jobs::Admitted;
use crate::runtime::Runtime;

#[derive(Clone, Debug)]
pub enum Caller {
    Client,
    Plugin(host::Chain),
}

impl Caller {
    pub fn chain(&self) -> host::Chain {
        match self {
            Caller::Client => host::Chain::default(),
            Caller::Plugin(chain) => chain.clone(),
        }
    }
}

impl fmt::Display for Caller {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Caller::Client => f.write_str("client"),
            Caller::Plugin(chain) => write!(f, "plugin:{}", chain.plugins().join(">")),
        }
    }
}

#[derive(Clone)]
pub struct CallContext {
    pub runtime: Arc<Runtime>,
    pub conn_id: u64,
    pub out: UnboundedSender<String>,
    pub caller: Caller,
    pub changed: Changed,
    pub pinned: Pinned,
}

impl CallContext {
    pub fn new(
        runtime: Arc<Runtime>,
        conn_id: u64,
        out: UnboundedSender<String>,
        caller: Caller,
    ) -> Self {
        CallContext {
            runtime,
            conn_id,
            out,
            caller,
            changed: Changed::default(),
            pinned: Pinned::default(),
        }
    }

    /// A call with no connection behind it, so nothing can be streamed back.
    pub fn detached(runtime: Arc<Runtime>, caller: Caller) -> Self {
        CallContext::new(runtime, 0, unbounded_channel().0, caller)
    }
}

/// A handler starts jobs through [`HandlerContext::jobs`], so each carries the
/// admission until it settles and none can forget or forge it.
#[derive(Clone)]
pub struct HandlerContext {
    call: CallContext,
    admission: host::Admission,
}

impl HandlerContext {
    /// An [`Admission`](host::Admission) comes from `Plugins::admit` only.
    pub fn new(call: CallContext, admission: host::Admission) -> Self {
        HandlerContext { call, admission }
    }

    pub fn jobs(&self) -> Admitted<'_> {
        self.call.runtime.jobs().admitted(self.admission.clone())
    }
}

impl std::ops::Deref for HandlerContext {
    type Target = CallContext;
    fn deref(&self) -> &CallContext {
        &self.call
    }
}
