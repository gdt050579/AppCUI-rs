//! TODO: connect PropertyGridEvents and EventData in `control_event_wrapper.rs`, `control_base.rs`,
//! `traits.rs`, `app_desktop.rs`, the prelude and the proc macros.

use super::{PropertyGrid, PropertyId};
use crate::{system::Handle, ui::common::traits::EventProcessStatus};

pub trait PropertyGridEvents {
    fn on_property_changed(&mut self, _handle: Handle<PropertyGrid>, _id: PropertyId) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}

#[derive(Copy, Clone)]
pub(crate) struct EventData {
    pub(crate) id: PropertyId,
}
