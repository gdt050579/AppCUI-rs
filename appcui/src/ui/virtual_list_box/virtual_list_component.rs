use super::list_items_cache::ListItemsCache;
use crate::input::*;
use crate::ui::common::traits::EventProcessStatus;
use crate::utils::ArenaIndex;
use appcui_proc_macro::*;

pub(crate) struct VirtualListComponent {
    pub(crate) cache: ListItemsCache,
    pub(crate) current_item: usize,
    pub(crate) top_item: usize,
    pub(crate) top_item_height_offset: i32,
    view_height: i32,
}

impl VirtualListComponent {
    pub(crate) fn new<F>(count: usize, cache_size: usize, alloc: F) -> Self
    where
        F: FnMut() -> ArenaIndex,
    {
        let mut obj = Self {
            cache: ListItemsCache::new(cache_size, alloc),
            current_item: 0,
            top_item: 0,
            top_item_height_offset: 0,
            view_height: 1,
        };
        obj.set_count(count);
        obj
    }

    #[inline(always)]
    pub(crate) fn count(&self) -> usize {
        self.cache.total_items()
    }

    pub(crate) fn set_count(&mut self, count: usize) {
        self.cache.set_total_items(count);
        self.current_item = self.current_item.min(count.saturating_sub(1));
        self.ensure_current_visible();
    }

    pub(crate) fn set_view_height(&mut self, height: u32) {
        self.view_height = height.clamp(1, i32::MAX as u32) as i32;
        self.ensure_current_visible();
    }

    // call this after the height of one or more items has changed
    pub(crate) fn refresh(&mut self) {
        self.clamp_top();
        self.update_cache();
    }

    // returns true if the current item has changed
    pub(crate) fn set_current_item(&mut self, index: usize) -> bool {
        let count = self.count();
        if count == 0 {
            return false;
        }
        let index = index.min(count - 1);
        let changed = index != self.current_item;
        self.current_item = index;
        self.ensure_current_visible();
        changed
    }

    pub(crate) fn on_keydown(&mut self, key: Key, _ch: char) -> EventProcessStatus {
        let count = self.count();
        if count == 0 {
            return EventProcessStatus::Ignored;
        }
        match key.value() {
            key!("Up") => {
                self.set_current_item(self.current_item.saturating_sub(1));
            }
            key!("Down") => {
                self.set_current_item(self.current_item.saturating_add(1));
            }
            key!("Home") => {
                self.set_current_item(0);
            }
            key!("End") => {
                self.set_current_item(count.saturating_sub(1));
            }
            key!("PageUp") => {
                let mut index = self.current_item;
                let mut rows = 0;
                while index > 0 && rows < self.view_height {
                    index -= 1;
                    rows += self.item_height(index);
                }
                self.set_current_item(index);
            }
            key!("PageDown") => {
                let mut index = self.current_item;
                let mut rows = 0;
                while index + 1 < count && rows < self.view_height {
                    rows += self.item_height(index);
                    index += 1;
                }
                self.set_current_item(index);
            }
            key!("Ctrl+Alt+Up") => self.scroll_rows(-1),
            key!("Ctrl+Alt+Down") => self.scroll_rows(1),
            _ => return EventProcessStatus::Ignored,
        }
        EventProcessStatus::Processed
    }

    pub(crate) fn on_mouse_event(&mut self, event: MouseEvent) -> EventProcessStatus {
        match event {
            MouseEvent::Pressed(d) | MouseEvent::DoubleClick(d) => {
                if let Some(index) = self.index_from_y(d.y) {
                    self.set_current_item(index);
                }
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(MouseWheelDirection::Up) => {
                self.scroll_rows(-1);
                EventProcessStatus::Processed
            }
            MouseEvent::Wheel(MouseWheelDirection::Down) => {
                self.scroll_rows(1);
                EventProcessStatus::Processed
            }
            _ => EventProcessStatus::Ignored,
        }
    }

    // the item under the Y coordinate (relative to the top of the view)
    pub(crate) fn index_from_y(&self, y: i32) -> Option<usize> {
        if y < 0 || y >= self.view_height {
            return None;
        }
        let count = self.count();
        let mut index = self.top_item;
        let mut item_y = self.top_item_height_offset;
        while index < count && item_y < self.view_height {
            let h = self.item_height(index);
            if y < item_y + h {
                return Some(index);
            }
            item_y += h;
            index += 1;
        }
        None
    }

    #[inline(always)]
    fn item_height(&self, index: usize) -> i32 {
        self.cache.item(index).map(|i| i.height.max(1) as i32).unwrap_or(1)
    }

    // the top position (item, offset) for which `index` is drawn at the bottom of the view
    fn top_for_bottom_item(&self, index: usize) -> (usize, i32) {
        let mut top = index;
        let mut offset = self.view_height - self.item_height(index);
        if offset < 0 {
            // the item is taller than the view - show its first line
            return (index, 0);
        }
        while offset > 0 && top > 0 {
            top -= 1;
            offset -= self.item_height(top);
        }
        (top, offset.min(0))
    }

    fn clamp_top(&mut self) {
        let count = self.count();
        if count == 0 {
            self.top_item = 0;
            self.top_item_height_offset = 0;
            return;
        }
        let (max_top, max_offset) = self.top_for_bottom_item(count - 1);
        if (self.top_item, -self.top_item_height_offset) > (max_top, -max_offset) {
            self.top_item = max_top;
            self.top_item_height_offset = max_offset;
        }
        let h = self.item_height(self.top_item);
        self.top_item_height_offset = self.top_item_height_offset.clamp(1 - h, 0);
    }

    #[inline(always)]
    pub(crate) fn is_item_visible(&self, index: usize) -> bool {
        index >= self.top_item && index < self.top_item + self.visible_items()
    }

    pub(crate) fn ensure_current_visible(&mut self) {
        let count = self.count();
        if count == 0 {
            self.top_item = 0;
            self.top_item_height_offset = 0;
            self.current_item = 0;
            return;
        }
        let current = self.current_item;
        if current < self.top_item || (current == self.top_item && self.top_item_height_offset < 0) {
            self.top_item = current;
            self.top_item_height_offset = 0;
        } else {
            let mut y = self.top_item_height_offset;
            let mut index = self.top_item;
            while index < current && y < self.view_height {
                y += self.item_height(index);
                index += 1;
            }
            if index < current || y + self.item_height(current) > self.view_height {
                (self.top_item, self.top_item_height_offset) = self.top_for_bottom_item(current);
            }
        }
        self.clamp_top();
        self.update_cache();
    }

    // scrolls the view (not the current item) with `rows` lines (negative = up)
    fn scroll_rows(&mut self, rows: i32) {
        let count = self.count();
        if count == 0 {
            return;
        }
        for _ in 0..rows.abs() {
            if rows < 0 {
                if self.top_item_height_offset < 0 {
                    self.top_item_height_offset += 1;
                } else if self.top_item > 0 {
                    self.top_item -= 1;
                    self.top_item_height_offset = 1 - self.item_height(self.top_item);
                }
            } else {
                self.top_item_height_offset -= 1;
                if -self.top_item_height_offset >= self.item_height(self.top_item) {
                    if self.top_item + 1 >= count {
                        self.top_item_height_offset += 1;
                        break;
                    }
                    self.top_item += 1;
                    self.top_item_height_offset = 0;
                }
            }
        }
        self.clamp_top();
        self.update_cache();
    }

    // number of items (starting with top_item) that are at least partially visible
    fn visible_items(&self) -> usize {
        let count = self.count();
        let mut index = self.top_item;
        let mut y = self.top_item_height_offset;
        while index < count && y < self.view_height {
            y += self.item_height(index);
            index += 1;
        }
        index - self.top_item
    }

    fn update_cache(&mut self) {
        let visible = self.visible_items();
        self.cache.ensure_visible(self.top_item, visible);
    }
}
