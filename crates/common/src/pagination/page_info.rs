use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Page;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub page: u32,
    pub page_size: u32,
    pub total_items: u64,
    pub total_pages: u64,
}

impl PageInfo {
    pub fn new(page: Page, total_items: u64) -> Self {
        let page_size = page.size();
        Self {
            page: page.number(),
            page_size,
            total_items,
            total_pages: total_items.div_ceil(u64::from(page_size)),
        }
    }
}
