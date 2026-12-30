use crate::ui::common::traits::EventProcessStatus;
use crate::input::*;
use super::list_items_cache::ListItemsCache;
pub(crate) struct VirtualListComponent {
    //cache: ListItemsCache,
}

impl VirtualListComponent {
    pub(crate) fn new(count: usize) -> Self {
        Self {}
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
