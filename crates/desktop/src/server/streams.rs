use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use api::servers::ConsoleRequest;
use tauri::async_runtime::JoinHandle;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Default)]
pub struct Streams {
    open: Mutex<Open>,
}

#[derive(Default)]
struct Open {
    last: u32,
    by_id: HashMap<u32, Stream>,
}

struct Stream {
    task: JoinHandle<()>,
    requests: Option<UnboundedSender<ConsoleRequest>>,
}

impl Streams {
    pub fn add(
        &self,
        task: JoinHandle<()>,
        requests: Option<UnboundedSender<ConsoleRequest>>,
    ) -> u32 {
        let mut open = self.open();
        open.last += 1;
        let id = open.last;
        open.by_id.insert(id, Stream { task, requests });
        id
    }

    pub fn request(&self, id: u32, request: ConsoleRequest) {
        if let Some(requests) = self
            .open()
            .by_id
            .get(&id)
            .and_then(|stream| stream.requests.as_ref())
        {
            let _ = requests.send(request);
        }
    }

    pub fn close(&self, id: u32) {
        if let Some(stream) = self.open().by_id.remove(&id) {
            stream.task.abort();
        }
    }

    pub fn clear(&self) {
        for (_, stream) in self.open().by_id.drain() {
            stream.task.abort();
        }
    }

    fn open(&self) -> MutexGuard<'_, Open> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
