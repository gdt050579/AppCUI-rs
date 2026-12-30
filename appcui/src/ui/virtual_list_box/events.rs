use super::VirtualListBox;
use crate::{system::Handle, ui::common::traits::EventProcessStatus};

pub trait VirtualListBoxEvents {
    fn on_items_needed(&self, _list: &mut VirtualListBox) {}
    fn on_current_item_changed(&mut self, _handle: Handle<VirtualListBox>, _index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_checked(&mut self, _handle: Handle<VirtualListBox>, _index: usize, _checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

#[allow(dead_code)]
#[derive(Copy, Clone)]
pub(crate) enum VirtualListBoxEventTypes {
    ItemsNeeded,
    CurrentItemChanged,
    ItemChecked,
}

#[allow(dead_code)]
#[derive(Copy, Clone)]
pub(crate) struct EventData {
    pub(crate) event_type: VirtualListBoxEventTypes,
    pub(crate) index: usize,
    pub(crate) checked: bool,
}
