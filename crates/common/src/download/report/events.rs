use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use super::Event;

#[derive(Debug, Clone)]
pub(in crate::download) struct Events(UnboundedSender<Event>);

impl Events {
    pub(in crate::download) fn channel() -> (Self, UnboundedReceiver<Event>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Self(sender), receiver)
    }

    pub(in crate::download) fn emit(&self, event: Event) {
        let _ = self.0.send(event);
    }
}
