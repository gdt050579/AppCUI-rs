use super::VirtualListBox;
use crate::{system::Handle, ui::common::traits::EventProcessStatus};
use std::ops::Range;

/// Events raised by a [`VirtualListBox`].
///
/// Implement this trait on the window (or the control) that handles the list. Only
/// `on_items_requested` is needed to show data; the other methods are optional.
pub trait VirtualListBoxEvents {
    /// Called when the list needs the items from `interval` (start inclusive, end exclusive).
    /// Answer with [`VirtualListBox::update_item`] / [`VirtualListBox::update_item_with`] (or
    /// [`VirtualListBox::set_item_error`]) for every index, now or later. Until then the items are
    /// shown with the loading text.
    fn on_items_requested(&mut self, _handle: Handle<VirtualListBox>, _interval: Range<usize>) {}
    /// Called when the current item changes (keyboard or mouse).
    fn on_current_item_changed(&mut self, _handle: Handle<VirtualListBox>, _index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    /// Called when the user checks or unchecks one item (`Space`, `Insert`, `Shift+Up/Down` or a click on its check box).
    fn on_item_checked(&mut self, _handle: Handle<VirtualListBox>, _index: usize, _checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    /// Called when the user checks or unchecks all the items at once (`Ctrl+A`).
    fn on_all_items_checked(&mut self, _handle: Handle<VirtualListBox>, _checked: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    /// Called when the user presses `Enter` or double clicks the current item.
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
