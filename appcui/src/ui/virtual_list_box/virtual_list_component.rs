use crate::ui::common::traits::EventProcessStatus;
use crate::input::*;
use super::list_items_cache::ListItemsCache;
pub(crate) struct VirtualListComponent {
    pub(crate) cache: ListItemsCache,
    pub(crate) current_item: usize,
    pub(crate) top_item: usize,
    pub(crate) top_item_height_offset: i32,
}

impl VirtualListComponent {
    pub(crate) fn new(count: usize) -> Self {
        todo!()
    }
    pub(crate) fn on_keydown(&mut self, key: Key, ch: char) -> EventProcessStatus {
        // to do
        EventProcessStatus::Ignored
    }
    pub(crate) fn on_mouse_event(&mut self, event: MouseEvent) -> EventProcessStatus {
        // to do
        EventProcessStatus::Ignored
    }
}
