use crate::runtime::bindings::hestia::kernel::permissions;
use crate::runtime::state::State;

impl permissions::Host for State {
    async fn granted(&mut self, permission: String) -> bool {
        self.reach.granted.contains(&permission)
    }

    async fn entries(&mut self) -> permissions::EntryScope {
        let scope = self.reach.entries.get();
        permissions::EntryScope {
            all: scope.all,
            ids: scope.ids,
        }
    }
}
