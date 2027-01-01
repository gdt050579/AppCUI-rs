use super::VirtualListBox;
use crate::{system::Handle, ui::common::traits::EventProcessStatus};
use std::ops::Range;

pub trait VirtualListBoxEvents {
    fn on_items_requested(&mut self, _handle: Handle<VirtualListBox>, _interval: Range<usize>) {}
    fn on_current_item_changed(&mut self, _handle: Handle<VirtualListBox>, _index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_checked(&mut self, _handle: Handle<VirtualListBox>, _index: usize, _checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_all_items_checked(&mut self, _handle: Handle<VirtualListBox>, _checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_action(&mut self, _handle: Handle<VirtualListBox>, _index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

#[derive(Copy, Clone)]
pub(crate) enum VirtualListBoxEventTypes {
    ItemsRequested,
    CurrentItemChanged,
    ItemChecked,
    AllItemsChecked,
    ItemAction,
}

#[derive(Copy, Clone)]
pub(crate) struct EventData {
    pub(crate) event_type: VirtualListBoxEventTypes,
    pub(crate) index: usize,
    pub(crate) end: usize,
    pub(crate) checked: bool,
}
