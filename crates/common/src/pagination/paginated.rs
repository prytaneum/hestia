use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Page, PageInfo};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Paginated<T> {
    pub data: Vec<T>,
    pub pagination: PageInfo,
}

impl<T> Paginated<T> {
    pub fn new(data: Vec<T>, page: Page, total_items: u64) -> Self {
        Self {
            data,
            pagination: PageInfo::new(page, total_items),
        }
    }

    pub fn slice(items: Vec<T>, page: Page) -> Self {
        let total = u64::try_from(items.len()).unwrap_or(u64::MAX);
        let skip = usize::try_from(page.offset()).unwrap_or(usize::MAX);
        let take = usize::try_from(page.size()).unwrap_or(usize::MAX);
        let data = items.into_iter().skip(skip).take(take).collect();
        Self::new(data, page, total)
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Paginated<U> {
        Paginated {
            data: self.data.into_iter().map(f).collect(),
            pagination: self.pagination,
        }
    }
}
