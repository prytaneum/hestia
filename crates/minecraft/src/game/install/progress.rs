use common::download::Progress;

#[derive(Debug, Clone, Copy)]
pub(crate) enum InstallProgress {
    Download(Progress),
    Process { done: u64, total: u64 },
}
