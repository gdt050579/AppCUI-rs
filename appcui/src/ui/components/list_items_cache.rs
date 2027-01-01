#![allow(dead_code)]

use std::ops::Range;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum ListItemStatus {
    Available,
    Requested,
    Error,
}
// the data is moved together with the item when the cache rotates; a move does not
// reallocate what T owns (String, Vec, ...), so every buffer is reused
// for a large T, use Box<T> to keep the rotation cheap
pub(crate) struct Item<T: Sized + Default> {
    pub(crate) status: ListItemStatus,
    pub(crate) height: u8,
    pub(crate) width: u16,
    pub(crate) data: T,
}
pub(crate) struct ListItemsCache<T: Sized + Default> {
    items: Vec<Item<T>>,
    count_items: usize,
    start_index: usize,
    total_items: usize,
    requested: Option<Range<usize>>,
}

impl<T> ListItemsCache<T> where T: Sized + Default {
    pub fn new(cache_size: usize) -> Self {
        Self {
            items: (0..cache_size)
                .map(|_| Item {
                    status: ListItemStatus::Requested,
                    height: 1,
                    width: 0,
                    data: T::default(),
                })
                .collect(),
            count_items: 0,
            start_index: 0,
            total_items: 0,
            requested: None,
        }
    }

    #[inline(always)]
    pub fn cache_size(&self) -> usize {
        self.items.len()
    }

    #[inline(always)]
    pub fn total_items(&self) -> usize {
        self.total_items
    }

    #[inline(always)]
    pub fn window(&self) -> Range<usize> {
        self.start_index..self.start_index + self.count_items
    }

    pub fn ensure_visible(&mut self, start: usize, count: usize) {
        if start >= self.total_items || count == 0 {
            return;
        }
        let count = count.min(self.total_items - start).min(self.items.len());
        if count == 0 || (start >= self.start_index && start + count <= self.start_index + self.count_items) {
            return;
        }
        // compute the new range
        let len = self.items.len();
        let padding = (len - count) / 2;
        let new_start = start.saturating_sub(padding).min(self.total_items.saturating_sub(len));
        // keep the items that already exists and mark the others for requested
        self.relocate(new_start);
    }

    fn relocate(&mut self, new_start: usize) {
        let len = self.items.len();
        let new_end = new_start.saturating_add(len).min(self.total_items);
        let new_count = new_end.saturating_sub(new_start);
        let old_start = self.start_index;
        let old_end = old_start + self.count_items;
        let keep_start = new_start.max(old_start);
        let keep_end = new_end.min(old_end);
        if keep_start < keep_end {
            if new_start >= old_start {
                self.items.rotate_left(new_start - old_start);
            } else {
                self.items.rotate_right(old_start - new_start);
            }
        }
        // after rotation items[i] corresponds to new_start + i
        self.start_index = new_start;
        self.count_items = new_count;
        // a pending request that was not consumed yet is limited to the new window
        self.requested = self.requested.take().and_then(|r| Self::intersect(r, new_start..new_end));
        for (i, item) in self.items.iter_mut().take(new_count).enumerate() {
            let index = new_start + i;
            if index < keep_start || index >= keep_end {
                item.status = ListItemStatus::Requested;
                item.height = 1;
                self.requested = Some(match self.requested.take() {
                    Some(r) => r.start.min(index)..r.end.max(index + 1),
                    None => index..index + 1,
                });
            }
        }
    }

    #[inline(always)]
    fn intersect(a: Range<usize>, b: Range<usize>) -> Option<Range<usize>> {
        let r = a.start.max(b.start)..a.end.min(b.end);
        if r.start < r.end {
            Some(r)
        } else {
            None
        }
    }

    pub fn set_total_items(&mut self, total: usize) {
        if total == self.total_items {
            return;
        }
        self.total_items = total;
        let new_start = self.start_index.min(total.saturating_sub(self.items.len()));
        self.relocate(new_start);
    }

    pub fn invalidate_range(&mut self, range: Range<usize>) {
        let Some(r) = Self::intersect(range, self.window()) else {
            return;
        };
        for index in r.clone() {
            let item = &mut self.items[index - self.start_index];
            item.status = ListItemStatus::Requested;
            item.height = 1;
        }
        self.requested = Some(match self.requested.take() {
            Some(p) => p.start.min(r.start)..p.end.max(r.end),
            None => r,
        });
    }

    #[inline(always)]
    pub fn invalidate_all(&mut self) {
        self.invalidate_range(self.window());
    }

    #[inline(always)]
    pub fn requested_range(&self) -> Option<Range<usize>> {
        self.requested.clone()
    }

    #[inline(always)]
    pub fn take_requested_range(&mut self) -> Option<Range<usize>> {
        self.requested.take()
    }

    #[inline(always)]
    fn slot(&self, index: usize) -> Option<usize> {
        if index >= self.start_index && index < self.start_index + self.count_items {
            Some(index - self.start_index)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn is_needed(&self, index: usize) -> bool {
        self.slot(index).is_some_and(|s| self.items[s].status == ListItemStatus::Requested)
    }

    pub fn set_available(&mut self, index: usize, height: u8, width: u16) {
        if let Some(s) = self.slot(index) {
            self.items[s].status = ListItemStatus::Available;
            self.items[s].height = height.max(1);
            self.items[s].width = width;
        }
    }

    // recomputes the size (height, width) of every available item in the cache
    pub fn update_sizes<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut T) -> (u8, u16),
    {
        for item in self.items.iter_mut().take(self.count_items) {
            if item.status == ListItemStatus::Available {
                let (height, width) = f(&mut item.data);
                item.height = height.max(1);
                item.width = width;
            }
        }
    }

    pub fn max_width(&self) -> u16 {
        self.items.iter().take(self.count_items).map(|i| i.width).max().unwrap_or(0)
    }

    pub fn set_error(&mut self, index: usize) {
        if let Some(s) = self.slot(index) {
            self.items[s].status = ListItemStatus::Error;
            self.items[s].height = 1;
            self.items[s].width = 0;
        }
    }

    #[inline(always)]
    pub fn item(&self, index: usize) -> Option<&Item<T>> {
        Some(&self.items[self.slot(index)?])
    }
    #[inline(always)]
    pub fn data(&self, index: usize) -> Option<&T> {
        Some(&self.items[self.slot(index)?].data)
    }
    #[inline(always)]
    pub fn data_mut(&mut self, index: usize) -> Option<&mut T> {
        let s = self.slot(index)?;
        Some(&mut self.items[s].data)
    }
}
