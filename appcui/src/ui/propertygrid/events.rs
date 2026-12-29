//! Events emitted by a [`struct@super::PropertyGrid`].
//!
//! Implement [`PropertyGridEvents`] on a window (or other parent) to write the changes the user
//! makes back into the object, and to react to selection changes and errors.

use super::{PropertyGrid, PropertyId};
use crate::{system::Handle, ui::common::traits::EventProcessStatus};

/// Events from a [`struct@super::PropertyGrid`].
///
/// Implement this on a window to react when the user changes a property, selects another one,
/// or when a new value can not be stored. Every method returns [`EventProcessStatus::Ignored`]
/// by default.
///
/// # Example
/// ```rust, no_run
/// use appcui::prelude::*;
///
/// #[derive(Properties)]
/// struct Settings {
///     #[Property(min: 1, max: 10)]
///     speed: u32,
/// }
///
/// #[Window(events = PropertyGridEvents)]
/// struct MyWin {
///     settings: Settings,
/// }
///
/// impl PropertyGridEvents for MyWin {
///     fn on_property_changed(&mut self, handle: Handle<PropertyGrid>, id: propertygrid::PropertyId) -> EventProcessStatus {
///         let _ = Window::update_control_with(handle, &mut self.settings, |grid, settings| grid.apply_change(id, settings));
///         EventProcessStatus::Processed
///     }
/// }
/// ```
pub trait PropertyGridEvents {
    /// Called when the user changes the value of a property (by committing an editor, toggling a
    /// boolean, or switching an optional property to or from `None`).
    ///
    /// The new value is held by the grid until [`PropertyGrid::apply_change`] is called with the
    /// same `id`. Until then the grid keeps showing the old value. If the change is not applied,
    /// it is dropped at the next change.
    fn on_property_changed(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    /// Called when another property becomes the current one (by keyboard, mouse or search).
    /// It is not called when a group header becomes the current row.
    fn on_property_selected(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    /// Called by [`PropertyGrid::set_object`], after the properties of the new object were read.
    fn on_object_changed(&mut self, _handle: Handle<PropertyGrid>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    /// Called when a new value is rejected: either the editor could not accept the text (for
    /// example a number out of its range) or the object's `set` method returned an error.
    /// `error` is the message. The grid also shows it in the value column until the next key or
    /// mouse press.
    fn on_property_update_error(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId, _error: &str) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

#[derive(Copy, Clone)]
pub(crate) enum PropertyGridEventTypes {
    PropertyChanged(PropertyId),
    PropertySelected(PropertyId),
    ObjectChanged,
    PropertyError(PropertyId),
}

#[derive(Copy, Clone)]
pub(crate) struct EventData {
    pub(crate) event_type: PropertyGridEventTypes,
}
