use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

pub(crate) fn kill_tree(root: u32) {
    let mut system = match System::new() {
        Ok(system) => system,
        Err(error) => {
            tracing::warn!(root, %error, "process information unavailable");
            return;
        }
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().without_tasks(),
    );

    let mut tree = vec![Pid::from_u32(root)];
    let mut next = 0;
    while let Some(&parent) = tree.get(next) {
        let children = system
            .processes()
            .iter()
            .filter(|(_, process)| process.parent() == Some(parent))
            .map(|(&pid, _)| pid);
        tree.extend(children);
        next += 1;
    }
    for process in tree.iter().filter_map(|pid| system.process(*pid)) {
        process.kill();
    }
    tracing::debug!(root, processes = tree.len(), "process tree killed");
}
