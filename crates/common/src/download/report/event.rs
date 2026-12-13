#[derive(Debug, Clone, Copy)]
pub(in crate::download) enum Event {
    Total(u64),
    Bytes(u64),
    Rewind(u64),
    File,
}
