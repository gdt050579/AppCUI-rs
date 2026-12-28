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
