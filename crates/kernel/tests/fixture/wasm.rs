use std::path::PathBuf;

pub fn wasm(component: PathBuf) -> Vec<u8> {
    std::fs::read(component).expect("read the guest component")
}
