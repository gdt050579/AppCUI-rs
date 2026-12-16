//! Events emitted by a [`struct@super::Rating`].
//!
//! Implement [`RatingEvents`] on a window (or other parent) to react when the
//! value changes.

use crate::{system::Handle, ui::common::traits::EventProcessStatus};
use super::Rating;

/// Events from a [`struct@super::Rating`].
///
/// Implement this on a window to react when the user changes the value.
/// The default method returns [`EventProcessStatus::Ignored`].
pub trait RatingEvents {
    /// Called when the user changes the value. `value` is the new value (0..=max).
    fn on_value_changed(&mut self, _handle: Handle<Rating>, _value: u8) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

#[derive(Copy, Clone)]
pub(crate) struct EventData {
    pub(crate) value: u8,
}
