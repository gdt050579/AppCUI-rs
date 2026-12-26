//! TODO: connect PropertyGridEvents and EventData in `control_event_wrapper.rs`, `control_base.rs`,
//! `traits.rs`, `app_desktop.rs`, the prelude and the proc macros.

use super::{PropertyGrid, PropertyId};
use crate::{system::Handle, ui::common::traits::EventProcessStatus};

pub trait PropertyGridEvents {
    fn on_property_changed(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_property_selected(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_object_changed(&mut self, _handle: Handle<PropertyGrid>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

#[derive(Copy, Clone)]
pub(crate) enum PropertyGridEventTypes {
    PropertyChanged(PropertyId),
    PropertySelected(PropertyId),
    ObjectChanged,
}

#[derive(Copy, Clone)]
pub(crate) struct EventData {
    pub(crate) event_type: PropertyGridEventTypes,
}
