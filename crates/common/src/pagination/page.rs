use serde::{Deserialize, Serialize};
use ts_rs::TS;

const FIRST_PAGE: u32 = 1;
const DEFAULT_SIZE: u32 = 50;
const MAX_SIZE: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default, rename_all = "camelCase")]
pub struct Page {
    pub page: u32,
    pub page_size: u32,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            page: FIRST_PAGE,
            page_size: DEFAULT_SIZE,
        }
    }
}

impl Page {
    pub fn number(self) -> u32 {
        self.page.max(FIRST_PAGE)
    }

    pub fn size(self) -> u32 {
        match self.page_size {
            0 => DEFAULT_SIZE,
            size => size.min(MAX_SIZE),
        }
    }

    pub fn capped(self, max_size: u32) -> Self {
        Self {
            page: self.number(),
            page_size: self.size().min(max_size),
        }
    }

    pub fn offset(self) -> u64 {
        u64::from(self.number() - FIRST_PAGE) * u64::from(self.size())
    }
}
