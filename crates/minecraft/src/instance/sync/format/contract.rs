use std::io;

use crate::instance::sync::entry::Values;

pub trait Format: Send + Sync {
    fn file(&self) -> &'static str;

    fn removable(&self) -> bool {
        false
    }

    fn limit(&self) -> Option<usize> {
        None
    }

    fn covers(&self, _file: &[u8], _key: &str) -> bool {
        true
    }

    fn blank(&self, data_version: Option<i32>) -> Vec<u8>;

    fn read(&self, file: &[u8]) -> io::Result<Values>;

    fn write(&self, file: &[u8], values: &Values) -> io::Result<Vec<u8>>;
}
