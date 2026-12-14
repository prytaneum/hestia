use std::collections::VecDeque;

pub struct Ring<T, const CAPACITY: usize>(VecDeque<T>);

impl<T, const CAPACITY: usize> Default for Ring<T, CAPACITY> {
    fn default() -> Self {
        Self(VecDeque::new())
    }
}

impl<T: Clone, const CAPACITY: usize> Ring<T, CAPACITY> {
    pub fn push(&mut self, item: T) {
        if self.0.len() == CAPACITY {
            self.0.pop_front();
        }
        self.0.push_back(item);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn to_vec(&self) -> Vec<T> {
        self.0.iter().cloned().collect()
    }
}
